//! Matched, reproducible design probes. Sample schedules before observing any weather.
use crate::{
    Error, Result,
    climate::Pathway,
    draw,
    world::{
        self, Campaign, Edition, Project,
        report::{Summary, maintained, strategy},
    },
};
use serde_json::{Value, json};

fn shuffled(seed: u32, path: Pathway) -> Campaign {
    let mut c = strategy(path, 1);
    for last in (1..6).rev() {
        let i = draw(seed, 0xd350, last as u32) as usize % (last + 1);
        c.plans.swap(i, last);
    }
    for p in &mut c.plans {
        p.energy.gas_limit = draw(seed, 0xd351, 0) % 25;
        p.energy.recycle_pct = draw(seed, 0xd352, 0) % 101;
        p.energy.hydro_pct = draw(seed, 0xd353, 0) % 101;
    }
    c
}

fn evaluate(c: &Campaign) -> Result<Value> {
    let (_, rows) = match world::replay(c) {
        Err(Error::Refused(_)) => return Ok(json!({"refused":true})),
        result => result?,
    };
    let end = &rows[74];
    let totals = Summary::from_rows(&rows);
    Ok(
        json!({"emissions":totals.emissions_tc,"food":totals.food_gap,"power":totals.power_gap,
       "habitat":end.regions.iter().map(|r|r.habitat_score).sum::<u64>(),
       "microK":end.weather.climate.surface,
       "support":end.regions.map(|r|r.support)}),
    )
}

fn results(cases: impl Iterator<Item = Campaign>) -> Result<Value> {
    let (mut clear, mut refused, mut gaps) = (0, 0, 0);
    for c in cases {
        match world::replay(&c) {
            Err(Error::Refused(_)) => refused += 1,
            Err(e) => return Err(e),
            Ok((_, years)) if Summary::from_rows(&years).first_gap.is_none() => clear += 1,
            Ok(_) => gaps += 1,
        }
    }
    Ok(json!({"clear":clear,"refused":refused,"gaps":gaps}))
}

fn seasons(c: &Campaign) -> Result<Value> {
    results((0..400).map(|seed| Campaign {
        weather_seed: Some(seed),
        ..c.clone()
    }))
}

pub fn report() -> Result<Value> {
    let mut report = vec![];
    for path in [Pathway::Steady, Pathway::Rise] {
        for edition in [Edition::V1, Edition::V2] {
            let shuffled = results((0..600).map(|seed| Campaign {
                edition,
                ..shuffled(seed, path)
            }))?;
            let base = Campaign {
                edition,
                ..strategy(path, 1)
            };
            let mut restored = base.clone();
            for p in &mut restored.plans[6..9] {
                p.projects = [Project::Restore; 3];
            }
            let mut row = json!({"path":path,"edition":edition,"shuffled600":shuffled,
                "shared":evaluate(&base)?,"restore":evaluate(&restored)?,
                "shared400":seasons(&base)?,"restore400":seasons(&restored)?});
            if edition == Edition::V2 {
                let upkeep = maintained(path, true)?;
                let mut habitat = upkeep.clone();
                habitat.plans[3].projects = [Project::Restore; 3];
                row["maintained"] = evaluate(&upkeep)?;
                row["maintained400"] = seasons(&upkeep)?;
                row["rewild"] = evaluate(&habitat)?;
                row["rewild400"] = seasons(&habitat)?;
            }
            report.push(row);
        }
    }
    Ok(json!(report))
}

pub fn mandate() -> Result<Value> {
    use world::{Edition, Plan, World};
    let path = Pathway::Steady;
    let open = World::open(path, None, Edition::V2)?;
    let idle = Plan::default();
    let (crisis, rows) = open.council(idle)?;
    let (back, second) = crisis.council(idle)?;
    let policy = |trade, sufficiency| -> Result<u64> {
        let (_, trial) = open.council(Plan {
            trade,
            sufficiency,
            ..idle
        })?;
        Ok(rows[0].regions[0].support - trial[0].regions[0].support)
    };
    let active = |renew: bool| -> Result<bool> {
        let mut state = open;
        for term in 0..6 {
            let mut p = Plan {
                trade: true,
                sufficiency: true,
                ..idle
            };
            if term == 0 || term == 5 && renew {
                p.projects[0] = Project::Canals;
            }
            state = state.council(p)?.0;
        }
        Ok(state.regions()[0]
            .expiries(state.year())
            .iter()
            .any(|(p, _)| *p == Project::Canals))
    };
    let opening = Edition::V2.climate().surface.value();
    let end = second[4].weather.climate.surface.value();
    Ok(
        json!([{"year":open.year(),"share":policy(true,false)?,"conserve":policy(false,true)?,
        "crisis":rows.iter().filter(|y|y.regions[1].food_gap*10>=y.regions[1].food_need).count(),
        "canBuild":u64::from(crisis.regions()[1].allows(Project::Canals)),
        "restored":back.regions()[1].allows(Project::Canals),
        "expired":!active(false)?,"renewed":active(true)?,"opening":opening,"rise":end-opening}]),
    )
}
