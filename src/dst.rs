//! Versioned deterministic simulation tests. No host clock, entropy or I/O.
//! Commands, storage cuts and deadlines come from independent counter streams.
use crate::{
    Error, Result,
    climate::{Pathway, Scenario},
    delta::*,
    draw,
    session::*,
};
use serde_json::{Value, json};
pub mod balance;
pub mod basin;
pub mod depth;
pub mod futures;
pub mod renewal;
pub mod search;
pub mod water;
pub mod world;

pub fn handover() -> Result<Vec<Value>> {
    [0, 4, 8]
        .into_iter()
        .map(|cap| {
            let policy = Policy {
                mill: Mill::Recycle,
                cap,
                first: First::Homes,
            };
            let first = State::opening(Scenario::default())?.plan(&Plan {
                projects: projects(3),
                policy,
            })?;
            let next = first.end.plan(&Plan {
                projects: projects(1),
                policy,
            })?;
            let s = &next.end;
            let gap = |run: &Run| {
                run.years
                    .last()
                    .map(|y| y.food_gap)
                    .ok_or(Error::Balance("handover year"))
            };
            Ok(
                json!({"cap":cap,"gap2029":gap(&first)?,"gap2034":gap(&next)?,"burned":s.carbon,
            "metal":s.metal,"open":s.land.open,"support":s.support,"votes":s.votes(),
            "eligible":s.cost(&[Project::Wind,Project::Recover]).reasons.is_empty()}),
            )
        })
        .collect()
}

fn draft(mut s: Session, plan: &Plan) -> Result<Session> {
    let edits = plan
        .projects
        .iter()
        .map(|&project| Event::Toggle { project })
        .chain([Event::Policy {
            policy: plan.policy,
        }]);
    for event in edits {
        match s.step(event)? {
            Transition::Ready(next) => s = next,
            Transition::Store(_) => return Err(Error::Balance("preview wrote storage")),
        }
    }
    Ok(s)
}

#[derive(Default)]
struct Store {
    bytes: Option<String>,
    commits: u32,
}
impl Store {
    fn commit(&mut self, write: &Write) -> Result<()> {
        self.bytes = Some(write.bytes()?);
        self.commits += 1;
        Ok(())
    }
    fn reload(&self) -> Result<Session> {
        Session::load(self.bytes.as_deref())
    }
    fn run(&mut self, s: &Session, event: Event) -> Result<Session> {
        match s.step(event)? {
            Transition::Ready(next) => Ok(next),
            Transition::Store(write) => {
                self.commit(&write)?;
                write.finish(true)
            }
        }
    }
}

pub fn interruptions() -> Result<Vec<Value>> {
    (0..3)
        .map(|cut| {
            let plan = Plan {
                projects: projects(3),
                policy: Policy {
                    mill: Mill::Recycle,
                    cap: 4,
                    first: First::Homes,
                },
            };
            let mut store = Store::default();
            let initial = draft(store.reload()?, &plan)?;
            let ticket = initial.ticket()?;
            let request = Event::Adopt {
                ticket: ticket.clone(),
            };
            let Transition::Store(write) = initial.step(request.clone())? else {
                return Err(Error::Balance("missing save"));
            };
            let control = write.next.save.current()?;
            match cut {
                0 => drop(write),
                1 => store.commit(&write)?,
                _ => {
                    store.commit(&write)?;
                    drop(write.finish(true)?);
                }
            }
            let loaded = store.reload()?;
            let loaded_year = loaded.save.current()?.year;
            let loaded_plans = loaded.save.count();
            let commits = store.commits;
            let restored = loaded.resume(&ticket)?;
            let first = store.run(&restored, request.clone())?;
            let second = store.run(&first, request)?;
            let save_before = store.bytes.clone();
            let mut changed = ticket;
            changed.plan.policy.cap = 8;
            let conflict = matches!(
                store.run(&second, Event::Adopt { ticket: changed }),
                Err(Error::Conflict)
            );
            let end = store.reload()?;
            if end.save.current()? != control {
                return Err(Error::Balance("recovery differs from control"));
            }
            Ok(
                json!({"cut":cut,"loadedYear":loaded_year,"loadedPlans":loaded_plans,
            "newCommits":store.commits-commits,"finalYear":end.save.current()?.year,
            "finalPlans":end.save.count(),"sameResult":first==second,"conflict":conflict,
            "saveUnchanged":store.bytes==save_before}),
            )
        })
        .collect()
}

pub fn check_years(start: &State, run: &Run) -> Result<()> {
    let mut previous = start.clone();
    let mut processed = 0;
    for y in &run.years {
        let irrigation = if run.end.irrigate && y.farms > 0 {
            y.farms.saturating_sub(2).max(1)
        } else {
            y.farms
        };
        if y.year != previous.year
            || y.water_used != y.mill_water + irrigation
            || y.water_used > y.river
            || y.homes + y.farms + y.mill_power != y.used
            || y.fuel != y.used.saturating_sub(y.renewable)
            || y.fuel > run.end.policy.cap
            || y.homes + y.power_gap != y.demand
            || y.food_gap != y.need.saturating_sub(y.harvest)
            || y.harvest != 3 * y.farms + y.mature.saturating_sub(4)
            || previous.support != y.support_before
            || previous.gas < y.fuel
        {
            return Err(Error::Replay(format!("year {} flow", y.year)));
        }
        previous.support = y.support;
        previous.year += 1;
        previous.gas -= y.fuel;
        previous.food_gap += y.food_gap;
        previous.power_gap += y.power_gap;
        processed += u32::from(y.processed);
    }
    run.end.audit()?;
    if run.end.year != previous.year
        || run.end.support != previous.support
        || run.end.gas != previous.gas
        || run.end.food_gap != previous.food_gap
        || run.end.power_gap != previous.power_gap
        || start.metal + processed != run.end.metal + run.cost.metal
        || start.ore
            != run.end.ore
                + if run.end.policy.mill == Mill::Mine {
                    processed
                } else {
                    0
                }
    {
        return Err(Error::Balance("five-year reconciliation"));
    }
    Ok(())
}

pub fn scenario(seed: u32) -> Scenario {
    let n = seed % 7;
    if n == 0 {
        return Scenario::default();
    }
    Scenario {
        pathway: match (n - 1) % 3 {
            0 => Pathway::Decline,
            1 => Pathway::Steady,
            _ => Pathway::Rise,
        },
        horizon: if n <= 3 { 2055 } else { 2100 },
        weather_seed: Some(draw(seed, 1, 0)),
    }
}

#[derive(Debug, Default, serde::Serialize)]
pub struct Coverage {
    pub years: u32,
    pub shortages: u32,
    pub refusals: u32,
    pub restorations: u32,
    pub retirements: u32,
    pub heat_changes: u32,
    pub recoveries: u32,
    pub storage_failures: u32,
    pub late_previews: u32,
}
fn policy(seed: u32, n: u32) -> Policy {
    let i = draw(seed, 2, n) % 18;
    Policy {
        cap: [0, 4, 8][(i % 3) as usize],
        mill: [Mill::Idle, Mill::Mine, Mill::Recycle][(i / 6) as usize],
        first: if i % 6 < 3 {
            First::Homes
        } else {
            First::Farms
        },
    }
}

// The scheduler serializes a worker's proposals. Failures can occur before
// commit, after commit, after acknowledgement or during the storage write.
pub fn campaign(seed: u32, stats: &mut Coverage, record: bool) -> Result<Value> {
    let scenario = scenario(seed);
    let mut state = State::opening(scenario)?;
    let mut store = Store::default();
    let mut session = store.reload()?;
    if scenario != Scenario::default() {
        session = store.run(&session, Event::Restart { scenario })?;
    }
    let mut events = vec![];
    let mut time = 0u32;
    let mut n = 0;
    let mut shortage = false;
    while !state.done() {
        let cut = draw(seed, 4, n) % 5;
        let attempted = draw(seed, 5, n) % 64;
        let mut plan = Plan {
            projects: projects(attempted),
            policy: policy(seed, n),
        };
        let rejected = state.cost(&plan.projects).reasons;
        if !rejected.is_empty() {
            if !matches!(state.plan(&plan), Err(Error::Refused(_))) {
                return Err(Error::Balance("invalid package accepted"));
            }
            stats.refusals += 1;
            let mut legal = state.legal();
            legal.push(0);
            plan.projects = projects(legal[(draw(seed, 6, n) as usize) % legal.len()]);
        }
        let control = state.plan(&plan)?;
        check_years(&state, &control)?;
        // Old and current preview results may arrive in either order. The
        // tie-breaker is issued order. Only the displayed ticket can commit.
        let old = session.ticket()?;
        let preview = draft(session, &plan)?;
        let ticket = preview.ticket()?;
        let mut deliveries = [
            (time + draw(seed, 3, n) % 8, 0, old),
            (time + draw(seed, 7, n) % 8, 1, ticket.clone()),
        ];
        deliveries.sort_by_key(|(at, sequence, _)| (*at, *sequence));
        let mut displayed = None;
        for (at, _, candidate) in &deliveries {
            time = *at;
            if candidate == &ticket {
                displayed = Some(candidate.clone());
            } else {
                if displayed.is_some() {
                    stats.late_previews += 1;
                }
                if !matches!(
                    preview.step(Event::Adopt {
                        ticket: candidate.clone()
                    }),
                    Err(Error::Stale)
                ) {
                    return Err(Error::Balance("stale preview accepted"));
                }
            }
        }
        let request = Event::Adopt {
            ticket: displayed.ok_or(Error::Stale)?,
        };
        let Transition::Store(write) = preview.step(request.clone())? else {
            return Err(Error::Balance("admission"));
        };
        let was = store.commits;
        match cut {
            0 => drop(write),
            1 => store.commit(&write)?,
            2 => {
                store.commit(&write)?;
                drop(write.finish(true)?);
            }
            3 => {
                if write.finish(false).is_ok() {
                    return Err(Error::Balance("failed write accepted"));
                }
                stats.storage_failures += 1;
            }
            _ => {
                store.commit(&write)?;
                session = write.finish(true)?;
                if session.save.current()? != control.end {
                    return Err(Error::Balance("commit"));
                }
            }
        }
        time += 1;
        let ready = store.reload()?.resume(&ticket)?;
        session = store.run(&ready, request.clone())?;
        session = store.run(&session, request.clone())?;
        if store.commits != was + 1 || session.save.current()? != control.end {
            return Err(Error::Replay(format!("seed {seed}, council {n}, retry")));
        }
        if record {
            events.push(
                json!({"time":time,"sequence":n,"previews":deliveries,"cut":cut,"attempt":attempted,"refusal":rejected,
            "request":request,"commits":store.commits,"effect":store.bytes,"observations":control}),
            );
        }
        stats.restorations += u32::from(plan.projects.contains(&Project::Restore));
        stats.heat_changes += u32::from(state.pressure() != control.end.pressure());
        for y in &control.years {
            stats.years += 1;
            stats.retirements += y.retired;
            let hungry = y.food_gap + y.power_gap > 0;
            stats.shortages += u32::from(hungry);
            stats.recoveries += u32::from(shortage && !hungry);
            shortage = hungry;
        }
        state = control.end;
        n += 1;
    }
    Ok(
        json!({"version":1,"generator":"splitmix64-v1","scheduler":1,"spec":hex::encode(<sha2::Sha256 as sha2::Digest>::digest(include_bytes!("../spec/editions.md"))),"case":"delta.annual","seed":seed,"scenario":scenario,"events":events,"end":state}),
    )
}

fn regenerate(trace: &Value) -> Result<Value> {
    let seed = trace["seed"]
        .as_u64()
        .and_then(|n| u32::try_from(n).ok())
        .ok_or(Error::Invalid("Invalid trace seed"))?;
    let mut regenerated = match trace["case"].as_str() {
        Some(basin::CASE) => basin::record(seed),
        Some(world::WATER) => world::record_edition(seed, crate::world::Edition::V3),
        Some(world::CASE) => world::record(seed),
        Some(world::MANDATE) => world::record_edition(seed, crate::world::Edition::V2),
        Some(futures::CASE) => futures::record(seed),
        Some("delta.annual") => campaign(seed, &mut Coverage::default(), true),
        _ => Err(Error::Invalid("Unknown replay case")),
    }?;
    // Accept published source fingerprints only for their own case.
    // Every input, observation and specification still has to match.
    const HARBOR: &str = "25656fb086b6630848ec8d1c653434c374e395ca92708c80c39597cbe4e076c8";
    const COUNCIL: &str = "52beb037f00e44dd732e3b808b707fc8e3e36022af66095400456d7d9f45af81";
    const WORLD_2: &str = "76e961927c745d6c2d025b5d4c7794258c961d006d0f02c2342719dbd2ace656";
    let previous: &[&str] = match trace["case"].as_str() {
        Some(world::CASE) => &[
            "3fb908e93c3700ce46d088897957efd1bff4aaec8c2ca928b5e8797c86aeee9d",
            WORLD_2,
            COUNCIL,
            HARBOR,
        ],
        Some(world::MANDATE) => &[WORLD_2, COUNCIL, HARBOR],
        Some(futures::CASE) => &[
            "078f2f31054d0eaac737770d38d516ee33b92e88bae4f8af382119b0e31d8881",
            "d75015d1a41cd2b01201bdc0995dc557570ffede3a5ee457e0a08563f5b0babd",
            "3ecfe36d460e4f75ff35ab075bd6a87776c80963494f90f3ce87e5c9c862c880",
            "031ea14ac82de78b9c6e9a71cf698af06dc9c038f1a2828cc9a516b972c397b2",
            "a5da9c1d5d26a6c2e943d3c2cbe1339a31b94ac36efaa1bc11c061319d1c1f2f",
        ],
        Some(basin::CASE) => &["4b1e53544ae3c0b84391e211a2151b6642ad9876b7fab9279cb6b0cf2fb9a72e"],
        _ => &[],
    };
    if let Some(digest) = trace["model"].as_str().filter(|v| previous.contains(v)) {
        regenerated["model"] = json!(digest);
    }
    Ok(regenerated)
}

pub fn verify(trace: &Value) -> Result<()> {
    compare(&regenerate(trace)?, trace, "trace")
}

// Keep the generator and one discrepant observation. All of its predecessors
// are regenerated from the seed, including any interrupted storage writes.
pub fn minimize(trace: &Value) -> Result<Value> {
    let mut baseline = regenerate(trace)?;
    let key = if baseline.get("events").is_some() {
        "events"
    } else {
        "years"
    };
    let expected = baseline[key].take();
    let mut recorded = trace.clone();
    let actual = recorded[key].take();
    compare(&baseline, &recorded, "inputs")?;
    let expected = expected
        .as_array()
        .ok_or(Error::Invalid("Missing reference history"))?;
    let actual = actual
        .as_array()
        .filter(|v| v.len() == expected.len())
        .ok_or(Error::Invalid("Reduction requires a complete history"))?;
    let (index, (a, b)) = expected
        .iter()
        .zip(actual)
        .enumerate()
        .find(|(_, (a, b))| a != b)
        .ok_or(Error::Invalid("No discrepancy to reduce"))?;
    let error = compare(a, b, &format!("trace.{key}[{index}]"))
        .err()
        .ok_or(Error::Invalid("Matching observation"))?;
    Ok(
        json!({"case":trace["case"],"seed":trace["seed"],"model":trace["model"],"spec":trace["spec"],
        "index":index,"observation":b,"failure":error.to_string()}),
    )
}

pub fn reproduce(witness: &Value) -> Result<Value> {
    let mut baseline = regenerate(witness)?;
    let key = if baseline.get("events").is_some() {
        "events"
    } else {
        "years"
    };
    let idx = witness["index"]
        .as_u64()
        .and_then(|n| usize::try_from(n).ok())
        .ok_or(Error::Invalid("Missing observation index"))?;
    let row = baseline[key]
        .get_mut(idx)
        .ok_or(Error::Invalid("Observation outside history"))?;
    *row = witness["observation"].clone();
    let small = minimize(&baseline)?;
    compare(&small, witness, "witness")?;
    Ok(json!({"reproduced":small["failure"]}))
}

pub fn compare(expected: &Value, actual: &Value, path: &str) -> Result<()> {
    if expected == actual {
        return Ok(());
    }
    match (expected, actual) {
        (Value::Object(a), Value::Object(b)) => {
            for (key, x) in a {
                compare(
                    x,
                    b.get(key)
                        .ok_or_else(|| Error::Replay(format!("{path}.{key}")))?,
                    &format!("{path}.{key}"),
                )?;
            }
        }
        (Value::Array(a), Value::Array(b)) => {
            for (i, (x, y)) in a.iter().zip(b).enumerate() {
                compare(x, y, &format!("{path}[{i}]"))?;
            }
        }
        _ => {}
    }
    Err(Error::Replay(path.into()))
}

/// Matched fixed seasons. Change only the heat model, emissions pathway or horizon.
pub fn climate_report() -> Result<Vec<Value>> {
    let mut baseline = Vec::new();
    let mut result = Vec::new();
    for pathway in [
        Pathway::Legacy,
        Pathway::Decline,
        Pathway::Steady,
        Pathway::Rise,
    ] {
        for horizon in [2055, 2100] {
            if pathway == Pathway::Legacy && horizon != 2055 {
                continue;
            }
            let mut s = State::opening(Scenario {
                pathway,
                horizon,
                weather_seed: None,
            })?;
            let mut divergence = None;
            let mut onset = None;
            while !s.done() {
                let run = s.plan(&s.unchanged())?;
                for y in run.years {
                    if pathway == Pathway::Legacy {
                        baseline.push(y.warming);
                    }
                    if y.warming > 0 {
                        onset.get_or_insert(y.year);
                    }
                    if baseline
                        .get((y.year - 2025) as usize)
                        .is_some_and(|&old| old != y.warming)
                    {
                        divergence.get_or_insert(y.year);
                    }
                }
                s = run.end;
            }
            result.push(
                json!({"pathway":pathway,"horizon":horizon,"firstHeat":onset,
                "divergence":divergence,"food":s.food_gap,"power":s.power_gap,
                "gasBurned":s.carbon,"climate":s.climate}),
            );
        }
    }
    Ok(result)
}
