//! Observe realized Basin ledgers and replay competing proposals on common weather.
use crate::{
    Error, Result,
    futures::renewal::{self, BASIN, DECISION, EARLY, LATE},
    world::{self, Campaign, Project, World, Year, report::Summary},
};
use serde::Serialize;
use serde_json::{Value, json};

fn common(a: &[Year], b: &[Year]) -> usize {
    a.iter().zip(b).take_while(|(l, r)| l == r).count()
}

fn observed(c: &Campaign) -> Result<Vec<Year>> {
    let (_, y) = world::replay(c)?;
    super::futures::routes(c, &y)?;
    Ok(y)
}

/// Check the identity of each changed project, in addition to the resulting food gap.
pub fn observations() -> Result<Value> {
    use Project::*;
    let [a, b, c] = renewal::schedules()?;
    let (region, expiry) = renewal::opening(&a)?;
    let mut idle = a.clone();
    idle.plans[DECISION].projects[BASIN] = Hold;
    let [renew, restore, recover, hold] = [
        observed(&a)?,
        observed(&b)?,
        observed(&c)?,
        observed(&idle)?,
    ];
    let mut expected = a.clone();
    expected.plans[6].projects[1] = Restore;
    let one_change = a.plans[6].projects[1] == Port && expected == b;
    expected.plans[10].projects[1] = Port;
    expected.plans[11].projects[1] = Wind;
    let swapped =
        b.plans[10].projects[1] == Wind && b.plans[11].projects[1] == Port && expected == c;
    let same_rules = a.edition == world::Edition::V2
        && a.weather_seed.is_none()
        && a.pathway == crate::climate::Pathway::Rise
        && [&restore, &recover].iter().all(|other| {
            renew.iter().zip(other.iter()).all(|(l, r)| {
                l.regions.map(|z| z.drought) == r.regions.map(|z| z.drought)
                    && l.weather.climate.outside == r.weather.climate.outside
            })
        });
    let [left, middle, right] = [&renew, &restore, &recover].map(|years| Summary::from_rows(years));
    let habitat = |years: &[Year]| {
        years[74]
            .regions
            .iter()
            .map(|r| r.habitat_score)
            .sum::<u64>()
    };
    let y = &restore[54];
    let r = y.regions[BASIN];
    Ok(json!([{
        "year":y.weather.year,"commonBeforeChoice":common(&renew,&restore),
        "commonBeforeRecovery":common(&restore,&recover),"sameRules":same_rules,
        "oneChange":one_change,"swapped":swapped,"capacity":region.capacity(),
        "expiry":expiry,"renewCost":region.cost(Port),"restoreCost":region.cost(Restore),
        "need":r.food_need,"harvest":r.harvest,"usable":r.stored-r.spoiled,
        "delta":y.transfer.food[0][BASIN],"highlands":y.transfer.food[2][BASIN],
        "firstGap":middle.first_gap,"gap":r.food_gap,"holdGap":hold[54].regions[BASIN].food_gap,
        "renewGap":left.food_gap,"restoredGap":middle.food_gap,"rescheduledGap":right.food_gap,
        "powerGap":left.power_gap+middle.power_gap+right.power_gap,
        "renewHabitat":habitat(&renew),"restoredHabitat":habitat(&restore),
        "rescheduledHabitat":habitat(&recover)
    }]))
}

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
struct Trials {
    clear: u32,
    gaps: u32,
    refused: u32,
    advanced: u32,
    first_refusals: Vec<Value>,
    first_holds: Vec<Value>,
}

fn evaluate(base: &Campaign, count: u32, adaptive: bool) -> Result<Trials> {
    let mut stats = Trials::default();
    'trial: for seed in 0..count {
        let mut c = base.clone();
        c.weather_seed = Some(seed);
        let mut state = World::open(c.pathway, c.weather_seed, c.edition)?;
        let mut held = false;
        let mut advanced = false;
        let mut history = Vec::with_capacity(75);
        for (term, p) in c.plans.iter_mut().enumerate() {
            // The adaptive rule can use the current council's information only.
            let basin = state.regions()[BASIN];
            if adaptive
                && term == EARLY
                && basin.allows(Project::Port)
                && !basin
                    .expiries(state.year())
                    .iter()
                    .any(|(work, _)| *work == Project::Port)
            {
                p.projects[BASIN] = Project::Port;
                advanced = true;
                stats.advanced += 1;
            }
            if advanced && term == LATE {
                p.projects[BASIN] = Project::Wind;
            }
            for (i, project) in p.projects.iter_mut().enumerate() {
                if let Some(reason) = state.regions()[i].blocker(*project) {
                    let event = json!({"seed":seed,"year":state.year(),"region":world::NAMES[i],
                        "project":project,"reason":reason});
                    if !adaptive {
                        stats.first_refusals.push(event);
                        stats.refused += 1;
                        continue 'trial;
                    }
                    if !held {
                        stats.first_holds.push(event);
                    }
                    held = true;
                    *project = Project::Hold;
                }
            }
            let (next, rows) = state.council(*p)?;
            history.extend(rows);
            state = next;
        }
        super::futures::routes(&c, &history)?;
        if Summary::from_rows(&history).first_gap.is_none() {
            stats.clear += 1;
        } else {
            stats.gaps += 1;
        }
    }
    Ok(stats)
}

pub fn sweep(count: u32) -> Result<Value> {
    sweep_for(count, world::Edition::V2)
}
pub fn sweep_for(count: u32, edition: world::Edition) -> Result<Value> {
    if edition == world::Edition::V1 {
        return Err(Error::Invalid("No renewal in v1"));
    }
    if !(1..=4096).contains(&count) {
        return Err(Error::Invalid("Choose 1 to 4096 weather seeds"));
    }
    let [renew, restore, reschedule] = renewal::schedules()?.map(|c| Campaign { edition, ..c });
    Ok(json!({"seeds":count,"renew":evaluate(&renew,count,false)?,
        "restore":evaluate(&restore,count,false)?,"reschedule":evaluate(&reschedule,count,false)?,
        "adaptive":evaluate(&restore,count,true)?}))
}
