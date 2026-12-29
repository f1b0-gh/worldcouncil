//! Separate fixed-budget search and weather validation for the opt-in water rules.
use crate::{
    Error, Result,
    climate::Pathway,
    world::{
        self, Campaign, Edition, Project, World, Year,
        report::{self, Summary},
    },
};
use serde_json::{Value, json};
use std::cmp::Reverse;

const TRAIN: std::ops::Range<u32> = 70000..70016;
const TEST: std::ops::Range<u32> = 90000..92000;

pub fn observations() -> Result<Value> {
    let mut c = report::maintained_for(Pathway::Rise, true, Edition::V3)?;
    c.plans[0].projects[0] = Project::Restore;
    c.plans[1].projects[0] = Project::Restore;
    // Leave all other slots idle so this is a water control, even under caretaker terms.
    for p in &mut c.plans {
        p.projects[1..].fill(Project::Hold);
    }
    for p in &mut c.plans[2..] {
        p.projects[0] = Project::Hold;
    }
    let (_, years) = world::replay(&c)?;
    super::futures::routes(&c, &years)?;
    let history = crate::futures::river::run(&years, Default::default())?;
    super::futures::river_rows(&history, &years)?;
    let mut out = Vec::new();
    for (n, y) in years.iter().enumerate() {
        let a = y.regions[0];
        let w = a.restoration.ok_or(Error::Balance("missing reserve"))?;
        let zones = if n < 5 { 1 } else { 2 };
        let remaining = history[n].water.inflow;
        out.push(
            json!({"year":y.weather.year,"river":a.river_gl,"remaining":remaining,
          "zones":zones,"expected":zones*20,"requested":w.requested,"used":w.used,
          "balanced":remaining+a.irrigation_gl+a.ecological_gl+w.used==a.river_gl,
          "capped":a.river_gl==1300u64.saturating_sub(100*u64::from(a.drought+a.pressure()))}),
        );
    }
    Ok(json!(out))
}

struct Run {
    rows: Vec<Year>,
    holds: u32,
    skipped_field: bool,
}
impl Run {
    fn habitat(&self) -> u64 {
        self.rows[74].regions.iter().map(|a| a.habitat_score).sum()
    }
}
fn run(c: &Campaign, seed: Option<u32>, audit: bool) -> Result<Run> {
    let mut journal = c.clone();
    journal.weather_seed = seed;
    let mut state = World::open(c.pathway, seed, c.edition)?;
    let mut rows = Vec::with_capacity(75);
    let mut holds = 0;
    let mut skipped_field = false;
    for plan in &mut journal.plans {
        for (project, r) in plan.projects.iter_mut().zip(state.regions()) {
            if !r.allows(*project) {
                skipped_field |= *project == Project::Restore;
                *project = Project::Hold;
                holds += 1;
            }
        }
        let (next, period) = state.council(*plan)?;
        rows.extend(period);
        state = next;
    }
    if audit {
        super::futures::routes(&journal, &rows)?;
    }
    Ok(Run {
        rows,
        holds,
        skipped_field,
    })
}

#[derive(Default, PartialEq, Eq, PartialOrd, Ord)]
struct Score {
    clear: u32,
    gaps: Reverse<u64>,
    habitat: u64,
    holds: Reverse<u32>,
    carbon: Reverse<u64>,
}
fn score(c: &Campaign) -> Result<Option<Score>> {
    let mut score = Score::default();
    for seed in std::iter::once(None).chain(TRAIN.map(Some)) {
        let r = run(c, seed, false)?;
        if seed.is_none() && r.holds > 0 {
            return Ok(None);
        }
        let s = Summary::from_rows(&r.rows);
        score.clear += u32::from(s.first_gap.is_none());
        score.gaps.0 += s.food_gap + s.power_gap;
        score.habitat += r.habitat();
        score.holds.0 += r.holds;
        score.carbon.0 += s.emissions_tc;
    }
    Ok(Some(score))
}

pub fn search() -> Result<Vec<Campaign>> {
    use Project::*;
    let mut c = report::maintained_for(Pathway::Rise, true, Edition::V3)?;
    let mut plans = vec![c.clone()];
    for _ in 1..=6 {
        let mut best = None;
        let mut chosen = None;
        // Add one early or mid-game field. Never count work that matures after the last harvest.
        for term in 0..14 {
            // The habitat score saturates at 8,000 km². A basin starts at
            // 5,000 km², as do the Highlands, while the Delta starts at 6,000.
            for (i, limit) in [2, 3, 3].into_iter().enumerate() {
                if c.plans[term].projects[i] == Restore
                    || c.plans.iter().filter(|p| p.projects[i] == Restore).count() >= limit
                {
                    continue;
                }
                let mut trial = c.clone();
                trial.plans[term].projects[i] = Restore;
                let candidate = score(&trial)?;
                if candidate > best {
                    best = candidate;
                    chosen = Some(trial);
                }
            }
        }
        c = chosen.ok_or(Error::Balance("no legal restoration"))?;
        for _ in 0..2 {
            for term in 0..15 {
                let mut trial = c.clone();
                trial.plans[term].sufficiency = !trial.plans[term].sufficiency;
                let candidate = score(&trial)?;
                if candidate > best {
                    best = candidate;
                    c = trial;
                }
                for i in 0..3 {
                    if c.plans[term].projects[i] == Restore {
                        continue;
                    }
                    for p in [Hold, Canals, Seeds, Retrofit, Wind, Granary, Port] {
                        if p == c.plans[term].projects[i] {
                            continue;
                        }
                        let mut trial = c.clone();
                        trial.plans[term].projects[i] = p;
                        let candidate = score(&trial)?;
                        if candidate > best {
                            best = candidate;
                            c = trial;
                        }
                    }
                }
            }
        }
        plans.push(c.clone());
    }
    Ok(plans)
}

fn evaluate(c: &Campaign) -> Result<Value> {
    let fixed = run(c, None, true)?;
    let summary = Summary::from_rows(&fixed.rows);
    let (mut clear, mut strict, mut refused) = (0, 0, 0);
    let mut complete = 0;
    for seed in TEST {
        let r = run(c, Some(seed), true)?;
        let ok = Summary::from_rows(&r.rows).first_gap.is_none();
        clear += usize::from(ok);
        complete += usize::from(ok && !r.skipped_field);
        strict += usize::from(ok && r.holds == 0);
        refused += usize::from(r.holds > 0);
    }
    Ok(
        json!({"habitat":fixed.habitat(),"food":summary.food_gap,"power":summary.power_gap,
      "fixedHolds":fixed.holds,"clear":clear,"clearWithAllFields":complete,"strict":strict,"refused":refused}),
    )
}
pub fn validate(mut plans: Vec<Campaign>) -> Result<Value> {
    if plans.len() != 7 {
        return Err(Error::Invalid("Supply seven water schedules"));
    }
    for (count, c) in plans.iter().enumerate() {
        if c.edition != Edition::V3
            || c.pathway != Pathway::Rise
            || c.weather_seed.is_some()
            || c.plans.len() != 15
            || c.plans
                .iter()
                .flat_map(|p| p.projects)
                .filter(|p| *p == Project::Restore)
                .count()
                != count
        {
            return Err(Error::Invalid(
                "Expected ordered v3 schedules with zero to six restorations",
            ));
        }
    }
    let mut early:Campaign=serde_json::from_value(serde_json::from_str::<Value>(include_str!("../../examples/early-restoration.json"))?["campaign"].take())?;
    early.edition = Edition::V3;
    let mut out =
        json!({"start":TEST.start,"seeds":TEST.len(),"earlyRestorationRise":evaluate(&early)?});
    for (path, name) in [
        (Pathway::Rise, "rise"),
        (Pathway::Steady, "steady"),
        (Pathway::Decline, "decline"),
    ] {
        let mut results = vec![];
        for c in &mut plans {
            c.pathway = path;
            results.push(evaluate(c)?);
        }
        out[name] = json!(results);
    }
    Ok(out)
}
