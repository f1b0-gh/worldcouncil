//! Observers for paired campaigns, recovery of construction materials and
//! public strategies. No expected values from Atka enter the simulation.
use crate::{
    Error, Result,
    climate::Pathway,
    futures::{
        self,
        atlas::{self, STRATEGIES},
        river::{self, Annual, Policy},
    },
    world::{self, Campaign, Project, Year, report::Summary},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

fn limit(row: &Year, from: usize, to: usize) -> u64 {
    if row.regions[from].port && row.regions[to].port {
        3000
    } else {
        1200
    }
}
/// Reconstruct both ends from pre-transfer accounts, checking every link
/// including those that cannot carry anything after an earlier delivery.
pub fn routes(c: &Campaign, rows: &[Year]) -> Result<()> {
    super::world::check(c, rows)?;
    for (n, y) in rows.iter().enumerate() {
        let mut stock = y
            .regions
            .map(|a| (a.harvest + a.stored - a.spoiled).saturating_sub(a.food_need));
        let mut need = y
            .regions
            .map(|a| a.food_need.saturating_sub(a.harvest + a.stored - a.spoiled));
        for offset in 0..3 {
            let i = (y.weather.year as usize + offset) % 3;
            for step in 1..=2 {
                let j = (i + step) % 3;
                let delivery = if c.plans[n / 5].trade {
                    stock[i].min(need[j]).min(limit(y, i, j))
                } else {
                    0
                };
                if delivery != y.transfer.food[i][j] {
                    return Err(Error::Replay(format!(
                        "{} freight {i} to {j}",
                        y.weather.year
                    )));
                }
                stock[i] -= delivery;
                need[j] -= delivery;
            }
        }
        for (i, a) in y.regions.iter().enumerate() {
            if stock[i] != a.remaining + a.surplus || need[i] != a.food_gap {
                return Err(Error::Replay(format!(
                    "{} unbalanced freight {i}",
                    y.weather.year
                )));
            }
        }
    }
    Ok(())
}
pub fn ports() -> Result<Value> {
    let [a, b] = futures::ports(None);
    let (_, left) = world::replay(&a)?;
    let (_, right) = world::replay(&b)?;
    routes(&a, &left)?;
    routes(&b, &right)?;
    let diff: Vec<_> = a
        .plans
        .iter()
        .zip(&b.plans)
        .enumerate()
        .filter(|(_, (x, y))| x != y)
        .collect();
    let (index, (x, y)) = diff.first().ok_or(Error::Balance("missing comparison"))?;
    let same = a
        .plans
        .iter()
        .zip(&b.plans)
        .all(|(p, q)| p.continuing() == q.continuing())
        && left
            .iter()
            .zip(&right)
            .all(|(p, q)| p.regions.map(|r| r.drought) == q.regions.map(|r| r.drought));
    let (l, r) = (&left[73], &right[73]);
    let (p, q) = (l.regions[0], r.regions[0]);
    let (grain, other) = (p.stored - p.spoiled, q.stored - q.spoiled);
    let imports = |year: &Year| world::flows(&year.transfer.food, 0).0;
    Ok(
        json!([{"year":l.weather.year,"fixedRising":a.pathway==Pathway::Rise && a.pathway==b.pathway && a.weather_seed.is_none() && b.weather_seed.is_none(),
        "commonYears":left.iter().zip(&right).take_while(|(l,r)|l==r).count(),
        "changedCouncil":2025+index*5,"changedPlans":diff.len(),
        "ports":x.projects.iter().filter(|&&p|p==Project::Port).count(),
        "holds":y.projects.iter().filter(|&&p|p==Project::Hold).count(),"sameRules":same,"routesMatch":true,
        "firstShipment":futures::first_shipment(&left,&right).unwrap_or_default(),
        "firstWith":Summary::from_rows(&left).first_gap.unwrap_or_default(),
        "firstWithout":Summary::from_rows(&right).first_gap.unwrap_or_default(),
        "need":p.food_need,"needWithout":q.food_need,"harvest":p.harvest,"harvestWithout":q.harvest,
        "stored":p.stored,"spoiled":p.spoiled,"usable":grain,"usableWithout":other,
        "limit":limit(l,2,0),"limitWithout":limit(r,2,0),"delivery":l.transfer.food[2][0],
        "deliveryWithout":r.transfer.food[2][0],"firstGapKt":p.food_gap,"secondGapKt":q.food_gap,
        "extraGrain":grain.abs_diff(other),"extraFreight":imports(l).abs_diff(imports(r)),
        "basinDelivery":l.transfer.food[2][1]}]),
    )
}

pub fn river_rows(history: &[Annual], world: &[Year]) -> Result<Vec<Value>> {
    if history.len() != 75 || world.len() != 75 {
        return Err(Error::Balance("river length"));
    }
    let (mut yard, mut scrap, mut transit, mut storage, mut foundry) = (600, 0, 0, 0, 900);
    let mut out = Vec::new();
    for (n, r) in history.iter().enumerate() {
        let a = world[n].regions[0];
        let (s, w) = (r.steel, r.water);
        let due = n.checked_sub(2).map_or(0, |i| history[i].steel.sent);
        let worn = if s.committed == 120 { 120 } else { 0 };
        let available = yard + due + s.recovered;
        let spent = s.yard + s.committed;
        let inlet = a.river_gl + storage;
        let outlet = a.irrigation_gl
            + a.ecological_gl
            + a.reserved_gl()
            + w.intake
            + w.closing
            + w.settlement
            + w.outlet;
        if r.year != 2025 + n as u32
            || s.total() != 1500
            || due != s.arrived
            || available != spent
            || transit + s.sent != s.transit + due
            || s.foundry + s.sent != foundry
            || scrap + s.retired + worn != s.scrap + s.recovered
            || s.recovered != scrap.min(120)
            || w.opening != storage
            || w.inflow + a.irrigation_gl + a.ecological_gl + a.reserved_gl() != a.river_gl
            || w.inflow != w.intake + w.upstream_out
            || w.opening + w.retained != w.released + w.closing
            || w.downstream != w.settlement + w.outlet
            || inlet != outlet
            || w.closing > 200
        {
            return Err(Error::Replay(format!("river accounts {}", r.year)));
        }
        let totals = r
            .votes
            .map(|v| (v.benefits.iter().sum::<u64>(), v.costs.iter().sum::<u64>()));
        if totals != [(r.services, r.work); 2]
            || r.votes
                .iter()
                .any(|v| v.votes != v.support.iter().filter(|&&b| b).count())
        {
            return Err(Error::Replay(format!("allocation {}", r.year)));
        }
        out.push(json!({"year":r.year,"metal":s.total(),"available":available,"spent":spent,"due":due,"arrived":s.arrived,
            "waterIn":inlet,"waterOut":outlet,"upstreamOut":w.upstream_out+w.released,
            "downstreamIn":w.downstream+w.retained,"work":r.work,"charged":totals[0].1,
            "delivered":r.services,"allocated":totals[0].0,"physicalMatch":totals[0]==totals[1],
            "votes":r.votes[0].votes,"age":w.age}));
        (yard, scrap, transit, storage, foundry) =
            (s.yard, s.scrap, s.transit, w.closing, s.foundry);
    }
    Ok(out)
}

pub fn river() -> Result<Vec<Value>> {
    let (_, world) = world::replay(&futures::ports(None)[0])?;
    river_rows(&river::run(&world, Policy::default())?, &world)
}

fn atlas_row(seed: u32) -> Result<Value> {
    let campaigns = STRATEGIES.map(|s| atlas::schedule(Pathway::Rise, seed, s));
    let mut accounted = 0;
    let mut weather = None;
    for c in &campaigns {
        match world::replay(c) {
            Ok((_, years)) => {
                routes(c, &years)?;
                let drought: Vec<_> = years.iter().map(|y| y.regions.map(|a| a.drought)).collect();
                if weather.as_ref().is_some_and(|old| *old != drought) {
                    return Err(Error::Balance("atlas weather"));
                }
                weather = Some(drought);
            }
            Err(Error::Refused(_)) => {}
            Err(e) => return Err(e),
        }
        accounted += 1;
    }
    let (_, opening) = world::World::new(Pathway::Rise, None)?.council(world::Plan::default())?;
    let climate = opening[0].weather.climate;
    let [a, b, c] = &campaigns;
    Ok(
        json!({"trial":seed,"policies":campaigns.len(),"requested":STRATEGIES.len(),"accounted":accounted,
        "paired":campaigns.iter().all(|c|c.weather_seed==Some(seed)),
        "distinct":a.plans!=b.plans && b.plans!=c.plans && a.plans!=c.plans,
        "outside":climate.outside.value(),"opening":climate.cumulative_mtc(),"regionBudget":climate.sector.value(),
        "checked":weather.is_some()}),
    )
}
pub fn atlas() -> Result<Vec<Value>> {
    (0..32).map(atlas_row).collect()
}

pub const CASE: &str = "world.futures_v1";
pub fn record(seed: u32) -> Result<Value> {
    let [a, b] = futures::ports(Some(seed));
    let (_, left) = world::replay(&a)?;
    let (_, right) = world::replay(&b)?;
    routes(&a, &left)?;
    routes(&b, &right)?;
    let policy = Policy {
        maintenance: if seed.is_multiple_of(2) {
            river::Maintenance::Repair
        } else {
            river::Maintenance::Replace
        },
        shipments: seed % 3 != 1,
        restore: seed % 5 != 1,
        passage: seed % 7 != 2,
        ..Policy::default()
    };
    let district = river::run(&left, policy)?;
    river_rows(&district, &left)?;
    let model = Sha256::digest(concat!(
        include_str!("../futures/mod.rs"),
        include_str!("../futures/atlas.rs"),
        include_str!("../futures/river.rs"),
        include_str!("../world/view.rs"),
        include_str!("../world/report.rs"),
        include_str!("../world/mod.rs"),
        include_str!("../world/region.rs"),
        include_str!("../climate.rs"),
        include_str!("../ecodyco/mod.rs"),
        include_str!("../ecodyco/stock.rs"),
        include_str!("../ecodyco/economy.rs")
    ));
    let spec = Sha256::digest(concat!(
        include_str!("../../spec/ports.json"),
        include_str!("../../spec/river.json"),
        include_str!("../../spec/atlas.json")
    ));
    Ok(
        json!({"case":CASE,"version":1,"generator":"splitmix64-v1","scheduler":1,"seed":seed,"model":hex::encode(model),"spec":hex::encode(spec),
        "campaigns":[a,b],"policy":policy,"years":district,"firstShipment":futures::first_shipment(&left,&right),
        "summaries":[Summary::from_rows(&left),Summary::from_rows(&right)],"atlas":atlas_row(seed)?}),
    )
}

pub fn sweep(count: u32) -> Result<Value> {
    if !(1..=65536).contains(&count) {
        return Err(Error::Invalid("Choose 1 to 65536 pairs"));
    }
    let mut outcomes = [0u32; 3];
    let mut invalid = [0u32; 2];
    let mut safe = [0u32; 2];
    let mut first = None;
    let mut range = [i64::MAX, i64::MIN];
    for seed in 0..count {
        let mut gaps = [0; 2];
        let mut feasible = true;
        for (i, input) in futures::ports(Some(seed)).iter().enumerate() {
            match world::replay(input) {
                Ok((_, years)) => {
                    routes(input, &years)?;
                    let s = Summary::from_rows(&years);
                    gaps[i] = s.food_gap;
                    safe[i] += u32::from(s.first_gap.is_none());
                    let policy = Policy {
                        shipments: seed.is_multiple_of(2),
                        restore: seed % 3 != 1,
                        passage: seed % 5 != 2,
                        maintenance: if i == 0 {
                            river::Maintenance::Repair
                        } else {
                            river::Maintenance::Replace
                        },
                        ..Policy::default()
                    };
                    let district = river::run(&years, policy)?;
                    river_rows(&district, &years)?;
                    if district != river::run(&years, policy)? {
                        return Err(Error::Replay(format!("district seed {seed}")));
                    }
                }
                Err(Error::Refused(_)) => {
                    invalid[i] += 1;
                    feasible = false;
                }
                Err(e) => return Err(e),
            }
        }
        if feasible {
            let saved = gaps[1] as i64 - gaps[0] as i64;
            range = [range[0].min(saved), range[1].max(saved)];
            let index = match saved.cmp(&0) {
                std::cmp::Ordering::Greater => 0,
                std::cmp::Ordering::Equal => 1,
                std::cmp::Ordering::Less => 2,
            };
            outcomes[index] += 1;
            if saved <= 0 && first.is_none() {
                first = Some(seed);
            }
        }
    }
    Ok(
        json!({"requested":count,"less":outcomes[0],"tie":outcomes[1],"more":outcomes[2],
        "infeasible":invalid,"noEssentialGap":safe,"firstNonImprovement":first,
        "avoidedKtRange":(range[0]<=range[1]).then_some(range)}),
    )
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Addition {
    id: String,
    reference_mtc: u64,
    actual_tc: u64,
}

/// Repartition the reference once, then apply actual gas and land releases.
/// A new region reducing its emissions must never increase the outside term.
pub fn inventory(input: &[Addition]) -> Result<Value> {
    use std::collections::BTreeSet;
    let mut ids: BTreeSet<_> = world::NAMES
        .map(|s| s.to_lowercase().replace(' ', "-"))
        .into_iter()
        .collect();
    let (_, opening) = world::World::new(Pathway::Steady, None)?.council(world::Plan::default())?;
    let reference = &opening[0];
    let mut actual = reference.emissions();
    let mut outside = world::OUTSIDE_MTC;
    let mut claimed = 0;
    for region in input {
        if region.id.is_empty()
            || region.id.len() > 48
            || region
                .id
                .split('-')
                .any(|part| part.is_empty() || !part.bytes().all(|b| b.is_ascii_lowercase()))
            || !ids.insert(region.id.clone())
            || region.reference_mtc == 0
        {
            return Err(Error::Invalid(
                "Expected a unique lowercase region ID and positive baseline",
            ));
        }
        outside = outside
            .checked_sub(region.reference_mtc)
            .ok_or(Error::Invalid("Outside budget exceeded"))?;
        claimed += region.reference_mtc;
        actual = actual
            .checked_add(region.actual_tc)
            .ok_or(Error::Invalid("Carbon overflow"))?;
    }
    let step = crate::climate::Climate::world().step(crate::climate::Emissions {
        year: 2025,
        sector_mtc: actual / 1_000_000,
        outside_mtc: outside,
    })?;
    let carry = actual % 1_000_000;
    Ok(
        json!([{"year":step.year,"reference":outside+claimed+reference.weather.climate.sector.value(),
        "claimed":claimed,"outside":outside,"available":actual+outside*1_000_000,
        "accounted":step.climate.cumulative_mtc()*1_000_000+carry,"carry":carry}]),
    )
}

/// Check three full journals and reconstruct the freight balance independently.
pub fn port_term() -> Result<Value> {
    let [a, b, c] = futures::harbor::schedules()?;
    let mut histories = Vec::new();
    for plan in [&a, &b, &c] {
        let (_, rows) = world::replay(plan)?;
        routes(plan, &rows)?;
        histories.push(rows);
    }
    let [renew, lapse, skip] = [&histories[0], &histories[1], &histories[2]];
    let mut expected = a.clone();
    expected.plans[10].projects[1] = Project::Hold;
    let only_renewal = expected == b;
    expected.plans[5].projects[1] = Project::Hold;
    let from = |years: &[Year], i: usize| years[61].transfer.food[i][1];
    let r = lapse[61].regions[1];
    Ok(
        json!([{"year":lapse[61].weather.year,"onlyRenewal":only_renewal,"onlyBuild":expected==c,
            "sameOpening":renew[..50]==lapse[..50] && lapse[..25]==skip[..25],
            "buildFirst":lapse[26].regions[1].port && !lapse[25].regions[1].port,
            "expires":lapse[54].regions[1].port && !lapse[55].regions[1].port && renew[55].regions[1].port,
            "skipFirst":Summary::from_rows(skip).first_gap,"lapseFirst":Summary::from_rows(lapse).first_gap,
            "renewClear":Summary::from_rows(renew).first_gap.is_none(),
            "need":r.food_need,"harvest":r.harvest,"gap":r.food_gap,
            "added":from(renew,2).checked_sub(from(lapse,2)),"displaced":from(lapse,0).checked_sub(from(renew,0))
        }]),
    )
}
