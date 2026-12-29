use serde_json::{Value, json};
use worldcouncil::{
    Result,
    climate::Pathway,
    dst,
    protocol::answer,
    world::{
        Campaign, Plan, Project, Trade, World, replay,
        report::{self, Summary},
    },
};

#[test]
fn old_delta_has_an_unavoidable_dry_year_tradeoff() {
    // Optimistic bound, with every efficiency upgrade, 8 gas available,
    // free land reconfiguration and even unrestricted wind construction.
    for (pressure, expected) in [(0, 40), (1, 38), (4, 32), (5, 32)] {
        let mut best = 0;
        for wind in 0u32..=24 {
            for marsh in 0..=24 - wind {
                let river = (12 + marsh / 4).saturating_sub(4 + pressure);
                let power = 4 + 4 * wind + 8;
                let homes = 8 + (2098 - 2025) / 10 + pressure - 2;
                if power < homes {
                    continue;
                }
                let crops = (24 - wind - marsh)
                    .min(if river == 0 { 0 } else { river + 2 })
                    .min(power - homes);
                best = best.max(3 * crops + marsh.saturating_sub(4));
            }
        }
        assert_eq!(best, expected);
        assert!(best < 30 + (2098 - 2025) / 5 - 3);
    }
}

#[test]
fn opening_carbon_reference_is_fixed_and_shared() -> Result<()> {
    let start = World::new(Pathway::Steady, None)?;
    let policy = Plan::default();
    let (_, ordinary) = start.council(policy)?;
    let mut clean = policy;
    clean.energy.gas_limit = 0;
    let (_, clean) = start.council(clean)?;
    let (a, b) = (ordinary[0], clean[0]);
    assert_eq!(a.population(), 30_000_000);
    assert_eq!(a.emissions(), 4_111_800);
    assert_eq!(a.carry_tc, 111_800);
    assert_eq!(a.weather.climate.cumulative_mtc(), 11500);
    assert_eq!(a.weather.climate.milli_ppm, 425615);
    assert_eq!(b.weather.climate.sector.value(), 0);
    assert_eq!(b.weather.climate.outside, a.weather.climate.outside);
    assert_eq!(b.weather.climate.deep, a.weather.climate.deep);
    assert!(a.weather.climate.surface.value() > b.weather.climate.surface.value());
    for r in ordinary.windows(2) {
        assert!(
            r[1].regions
                .iter()
                .all(|region| region.pressure() == r[0].weather.climate.pressure())
        );
    }
    Ok(())
}

#[test]
fn one_region_cannot_spend_anothers_stocks() -> Result<()> {
    let world = World::new(Pathway::Steady, None)?;
    let plan = Plan {
        trade: true,
        ..Plan::default()
    };
    let (_, isolated) = world.council(Plan::default())?;
    let (_, open) = world.council(plan)?;
    assert_eq!(isolated[0].transfer, Trade::default());
    assert!(isolated[0].food_gap() > 0);
    assert_eq!(open[0].food_gap(), 0);
    assert_eq!(isolated[0].emissions(), open[0].emissions());
    for i in 0..3 {
        let r = open[0].regions[i];
        let f = open[0].transfer.food;
        assert_eq!(
            r.harvest + f.iter().map(|row| row[i]).sum::<u64>(),
            r.food_need + r.surplus + f[i].iter().sum::<u64>()
        );
    }
    let mut expansion = plan;
    expansion.projects[1] = Project::Expand;
    let (_, changed) = world.council(expansion)?;
    assert_eq!(changed[0].emissions(), open[0].emissions() + 100000);
    assert_eq!(changed[0].regions[1].harvest, open[0].regions[1].harvest);
    assert_eq!(
        changed[1].regions[1].land.habitat + 1000,
        open[1].regions[1].land.habitat
    );
    assert!(changed[1].regions[1].habitat_score < open[1].regions[1].habitat_score);
    Ok(())
}

#[test]
fn resilience_depends_on_actual_investment_and_transfers() -> Result<()> {
    for pathway in [Pathway::Decline, Pathway::Steady, Pathway::Rise] {
        let input = report::strategy(pathway, 1);
        let (end, rows) = replay(&input)?;
        assert_eq!(end.year(), 2100);
        assert!(end.council(Plan::default()).is_err());
        assert_eq!(Summary::from_rows(&rows).first_gap, None);
        assert!(rows[73].transfer.food.iter().flatten().sum::<u64>() > 0);
        dst::world::check(&input, &rows)?;
        let (_, inaction) = replay(&report::strategy(pathway, 0))?;
        assert!(inaction[73].food_gap() > 0);
        let (_, growth) = replay(&report::strategy(pathway, 2))?;
        assert_eq!(
            Summary::from_rows(&growth).first_gap.is_some(),
            pathway == Pathway::Rise
        );
    }
    let mut input = report::strategy(Pathway::Rise, 1);
    for p in &mut input.plans {
        for project in &mut p.projects {
            if *project == Project::Port {
                *project = Project::Hold;
            }
        }
    }
    let (_, narrow) = replay(&input)?;
    assert!(narrow[73].food_gap() > 0);
    Ok(())
}

#[test]
fn world_atka_and_tamper_checks() -> Result<()> {
    let rows = dst::world::observations()?;
    assert_eq!(rows.len(), 75);
    let sample: Value = serde_json::from_str(include_str!("../spec/world-drought.json"))?;
    assert_eq!(json!(&rows[73..74]), sample);
    for (i, row) in rows.iter().enumerate() {
        assert_eq!(row["year"], 2025 + i);
    }
    let mut trace = dst::world::record(7)?;
    dst::verify(&trace)?;
    trace["years"][73]["transfer"]["food"][1][0] = json!(55555);
    assert!(
        dst::verify(&trace)
            .unwrap_err()
            .to_string()
            .contains("years[73].transfer.food")
    );
    let input = report::strategy(Pathway::Rise, 1);
    let (_, mut years) = replay(&input)?;
    years[73].regions[1].food_gap += 1;
    assert!(dst::world::check(&input, &years).is_err());
    Ok(())
}

#[test]
fn invalid_plans_and_replayed_browser_actions() {
    let ask = |v: Value| answer(v.to_string().as_bytes());
    let mut plan = Plan::default();
    plan.projects[0] = Project::Canals;
    let preview = ask(json!({"kind":"world","action":{"type":"preview","plan":plan}}));
    assert_eq!(preview["view"]["year"], 2025);
    assert_eq!(preview["view"]["campaign"]["plans"], json!([]));
    let adopted = ask(json!({"kind":"world","action":{"type":"adopt","plan":plan}}));
    let campaign = &adopted["view"]["campaign"];
    assert_eq!(adopted["view"]["year"], 2030);
    assert_eq!(adopted["view"]["years"], preview["view"]["years"]);
    let undo = ask(json!({"kind":"world","campaign":campaign,"action":{"type":"undo"}}));
    assert_eq!(undo, preview);
    for request in [
        json!({"kind":"world","campaign":campaign,"action":{"type":"adopt","plan":plan}}),
        json!({"kind":"world","campaign":{"pathway":"steady","plans":[],"gas":123}}),
        json!({"kind":"world","campaign":{"pathway":"legacy","plans":[]}}),
        json!({"kind":"world","campaign":{"pathway":"rise","plans":vec![plan;16]}}),
        json!({"kind":"world","action":{"type":"undo"}}),
    ] {
        assert!(ask(request)["error"].is_string());
    }
    plan.energy.gas_limit = 25;
    assert!(
        replay(&Campaign {
            plans: vec![plan],
            ..Campaign::default()
        })
        .is_err()
    );
}

#[test]
fn deterministic_worlds() -> Result<()> {
    for seed in 0..256 {
        dst::world::exercise(seed)?;
    }
    Ok(())
}
