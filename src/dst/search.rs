//! Candidate selection has no access to validation results or fixtures.
use crate::{
    Error, Result,
    climate::Pathway,
    world::{
        self, Campaign, Edition, Project, World,
        report::{self, Summary},
    },
};
use serde_json::{Value, json};
use std::cmp::Reverse;

const TRAIN: std::ops::Range<u32> = 10000..10016;
const VALIDATE: std::ops::Range<u32> = 50000..52000;

#[derive(Default, PartialEq, Eq, PartialOrd, Ord)]
struct Score {
    habitat: u64,
    support: u64,
    blocked: Reverse<u64>,
    carbon: Reverse<u64>,
}

fn score(c: &Campaign) -> Result<Option<Score>> {
    let mut total = Score::default();
    for seed in std::iter::once(None).chain(TRAIN.map(Some)) {
        let mut state = World::open(c.pathway, seed, c.edition)?;
        for mut plan in c.plans.iter().copied() {
            for (p, r) in plan.projects.iter_mut().zip(state.regions()) {
                if !r.allows(*p) {
                    if seed.is_none() {
                        return Ok(None);
                    }
                    *p = Project::Hold;
                    total.blocked.0 += 1;
                }
            }
            let (next, rows) = state.council(plan)?;
            state = next;
            for y in rows {
                if y.food_gap() + y.power_gap() > 0 {
                    return Ok(None);
                }
                total.carbon.0 += y.emissions();
                if y.weather.year == 2099 {
                    total.habitat += y.regions.iter().map(|r| r.habitat_score).sum::<u64>();
                    total.support += y
                        .regions
                        .iter()
                        .map(|r| r.support)
                        .min()
                        .ok_or(Error::Balance("empty region set"))?;
                }
            }
        }
    }
    Ok(Some(total))
}

pub fn optimize() -> Result<Campaign> {
    use Project::*;
    let mut plan = report::maintained(Pathway::Rise, true)?;
    let mut best = score(&plan)?;
    for _ in 0..10 {
        let mut chosen = None;
        for i in 0..3 {
            for k in 0..14 {
                if plan.plans[k].projects[i] == Restore {
                    continue;
                }
                let mut probe = plan.clone();
                probe.plans[k].projects[i] = Restore;
                let candidate = score(&probe)?;
                if candidate > best {
                    best = candidate;
                    chosen = Some(probe);
                }
            }
        }
        let Some(next) = chosen else { break };
        plan = next;
    }
    for _ in 0..3 {
        for i in 0..3 {
            for k in 0..15 {
                for project in [Hold, Restore, Wind, Canals, Seeds, Granary, Retrofit, Port] {
                    if plan.plans[k].projects[i] == project {
                        continue;
                    }
                    let mut probe = plan.clone();
                    probe.plans[k].projects[i] = project;
                    let candidate = score(&probe)?;
                    if candidate > best {
                        best = candidate;
                        plan = probe;
                    }
                }
            }
        }
        for k in 0..15 {
            let mut probe = plan.clone();
            probe.plans[k].sufficiency = !probe.plans[k].sufficiency;
            let candidate = score(&probe)?;
            if candidate > best {
                best = candidate;
                plan = probe;
            }
        }
    }
    best.ok_or(Error::Balance("no admissible schedule in search"))?;
    Ok(plan)
}

fn evaluate(c: &Campaign) -> Result<Value> {
    let (_, fixed) = world::replay(c)?;
    super::futures::routes(c, &fixed)?;
    let last = fixed.last().ok_or(Error::Balance("empty schedule"))?;
    let totals = Summary::from_rows(&fixed);
    let mut refused = 0;
    let mut clear = 0;
    let mut strict_clear = 0;
    let mut first_hold = None;
    let mut first_gap = None;
    let mut min_habitat = u64::MAX;
    let mut carbon = 0u64;
    let mut support = 0u64;
    for seed in VALIDATE {
        let mut journal = c.clone();
        journal.weather_seed = Some(seed);
        let mut state = World::open(c.pathway, Some(seed), c.edition)?;
        let mut amended = false;
        let mut history = Vec::with_capacity(75);
        for p in &mut journal.plans {
            for (i, (project, region)) in p.projects.iter_mut().zip(state.regions()).enumerate() {
                if let Some(reason) = region.blocker(*project) {
                    first_hold.get_or_insert_with(||json!({"seed":seed,"year":state.year(),"region":world::NAMES[i],"project":project,"reason":reason}));
                    *project = Project::Hold;
                    amended = true;
                }
            }
            let (next, rows) = state.council(*p)?;
            history.extend(rows);
            state = next;
        }
        // Strict and skip rules agree up to the first substitution.
        refused += usize::from(amended);
        super::futures::routes(&journal, &history)?;
        let s = Summary::from_rows(&history);
        if let Some(year) = s.first_gap {
            first_gap.get_or_insert_with(|| json!({"seed":seed,"year":year}));
        } else {
            clear += 1;
            strict_clear += usize::from(!amended);
        }
        let end = history.last().ok_or(Error::Balance("missing handover"))?;
        min_habitat = min_habitat.min(end.regions.iter().map(|r| r.habitat_score).sum());
        carbon += s.emissions_tc;
        support += end
            .regions
            .iter()
            .map(|r| r.support)
            .min()
            .ok_or(Error::Balance("missing region"))?;
    }
    let count = VALIDATE.len();
    Ok(json!({
        "fixed":{"habitat":last.regions.iter().map(|r|r.habitat_score).sum::<u64>(),
            "support":last.regions.map(|r|r.support),"carbonTc":totals.emissions_tc,"foodGap":totals.food_gap,"powerGap":totals.power_gap},
        "strict":{"clear":strict_clear,"gaps":count-strict_clear-refused,"refused":refused},
        "skip":{"clear":clear,"gaps":count-clear,"minHabitat":min_habitat,"carbonTcSum":carbon,
            "minSupportSum":support,"firstHold":first_hold,"firstGap":first_gap}
    }))
}

/// A separate command accepts the frozen journal so testing can never select a move.
pub fn validate(c: &Campaign) -> Result<Value> {
    if c.edition != Edition::V2
        || c.pathway != Pathway::Rise
        || c.plans.len() != 15
        || c.weather_seed.is_some()
    {
        return Err(Error::Invalid(
            "Supply 15 World v2 plans under rising emissions with fixed seasons",
        ));
    }
    Ok(
        json!({"validationStart":VALIDATE.start,"seeds":VALIDATE.len(),
        "maintenance":evaluate(&report::maintained(Pathway::Rise,true)?)?,"candidate":evaluate(c)?}),
    )
}
