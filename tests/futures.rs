use serde_json::{Value, json};
use worldcouncil::{
    Result,
    climate::Pathway,
    dst,
    futures::{
        self,
        atlas::{self, Priority, Strategy},
        river::{self, Maintenance, Policy},
    },
    protocol::answer,
    world::{self, Campaign, Plan, Project, report::Summary},
};

fn explore(task: Value) -> Value {
    answer(json!({"kind":"explore","task":task}).to_string().as_bytes())
}

#[test]
fn ports_isolate_one_decision_and_identify_both_sources() -> Result<()> {
    let observed = dst::futures::ports()?;
    assert_eq!(
        observed,
        serde_json::from_str::<Value>(include_str!("../spec/ports-case.json"))?
    );
    let mut false_account: Value =
        serde_json::from_str(include_str!("../spec/wrong-freight.json"))?;
    assert_ne!(observed, false_account);
    false_account[0]["extraGrain"] = json!(294);
    false_account[0]["extraFreight"] = json!(34);
    assert_eq!(observed, false_account);
    let original = explore(json!({"type":"ports","side":0}));
    let other =
        explore(json!({"type":"ports","side":1,"answer":{"year":2089,"grain":0,"freight":328}}));
    let c = &other["view"]["comparison"];
    assert_eq!(
        c["check"],
        json!({"year":true,"grain":false,"freight":false})
    );
    assert_eq!(c["decisions"], json!([2050]));
    assert_eq!(c["firstShipment"], 2064);
    assert_eq!(c["accounts"], original["view"]["comparison"]["accounts"]);
    let food = &c["accounts"][0][73]["regions"][0];
    assert_eq!(food["reserveUsed"], 294);
    assert_eq!(food["incoming"][2], 1234);
    assert_eq!(food["limits"][2], 3000);
    assert_eq!(c["accounts"][1][73]["regions"][0]["gap"], 328);
    assert_eq!(c["accounts"][1][73]["regions"][0]["limits"][2], 1200);
    let good =
        explore(json!({"type":"ports","side":1,"answer":{"year":2089,"grain":294,"freight":34}}));
    assert_eq!(
        good["view"]["comparison"]["check"],
        json!({"year":true,"grain":true,"freight":true})
    );
    Ok(())
}

#[test]
fn pin_edit_and_reopen_use_the_real_campaign_reducer() {
    let campaign = Campaign {
        weather_seed: Some(85),
        ..Campaign::default()
    };
    let draft = Plan {
        projects: [Project::Seeds; 3],
        ..Plan::default()
    };
    let position = json!({"campaign":campaign,"draft":draft});
    let pin = explore(json!({"type":"pin","position":position}));
    let pair = &pin["view"]["comparison"]["pair"];
    assert_eq!(pair, &json!([position, position]));
    let change = Plan {
        trade: true,
        ..draft
    };
    let edit = json!({"type":"adopt","plan":change});
    let adopt = explore(json!({"type":"branch","pair":pair,"side":1,"edit":edit}));
    let next = &adopt["view"]["comparison"]["pair"];
    assert_eq!(next[0], position);
    assert_eq!(next[1]["campaign"]["plans"], json!([change]));
    let back = explore(json!({"type":"branch","side":0,"pair":next}));
    assert_eq!(back["view"]["years"], pin["view"]["years"]);
    let reopened = explore(json!({"type":"branch","side":1,"pair":next,"edit":{"type":"undo"}}));
    assert_eq!(reopened["view"]["draft"], json!(change));
    assert_eq!(reopened["view"]["campaign"], json!(campaign));
    assert_eq!(
        reopened["view"]["comparison"]["accounts"][1][5]["phase"],
        "Projection"
    );
    assert_eq!(
        adopt["view"]["comparison"]["accounts"][1][0]["phase"],
        "Adopted"
    );
    assert_eq!(
        adopt["view"]["comparison"]["accounts"][1][5]["phase"],
        "Draft"
    );
    let mut forged = next.clone();
    forged[1]["campaign"]["weatherSeed"] = json!(9);
    for invalid in [
        json!({"type":"branch","pair":next,"side":0,"edit":edit}),
        json!({"type":"branch","pair":forged,"side":1}),
        json!({"type":"branch","pair":next,"side":2}),
        json!({"type":"ports","side":3}),
        json!({"type":"pin","position":{"campaign":futures::ports(None)[0],"draft":draft}}),
    ] {
        assert!(explore(invalid)["error"].is_string());
    }
}

#[test]
fn real_work_delays_and_recovers_steel_without_duplicating_it() -> Result<()> {
    let (_, world) = world::replay(&futures::ports(None)[0])?;
    let run = |maintenance, shipments| {
        river::run(
            &world,
            Policy {
                maintenance,
                shipments,
                ..Policy::default()
            },
        )
    };
    let repair = run(Maintenance::Repair, true)?;
    let replace = run(Maintenance::Replace, true)?;
    let local = run(Maintenance::Repair, false)?;
    for history in [&repair, &replace, &local] {
        assert_eq!(history[0].steel.building, 600);
        assert_eq!(history[1].steel.installed, 0);
        assert_eq!(history[2].steel.installed, 600);
        assert_eq!(history[2].year, 2027);
        assert_eq!(dst::futures::river_rows(history, &world)?.len(), 75);
    }
    assert_eq!(
        (
            repair[0].steel.sent,
            repair[1].steel.arrived,
            repair[2].steel.arrived
        ),
        (300, 0, 300)
    );
    assert_eq!(repair[12].steel.committed, 120);
    assert_eq!(repair[12].steel.installed, 600);
    assert_eq!(repair[17].steel.retired, 600);
    assert_eq!(replace[12].steel.retired, 600);
    assert_eq!(replace[12].steel.building, 600);
    assert_eq!(local[12].steel.retired, 600);
    assert_eq!(local[12].steel.recovered, 0);
    assert_eq!(local[13].steel.recovered, 120);
    assert_eq!(local[17].steel.building, 600);
    let mut changed = repair;
    changed[1].steel.arrived += 1;
    assert!(dst::futures::river_rows(&changed, &world).is_err());
    Ok(())
}

#[test]
fn downstream_balance_and_coalitions_are_observable() -> Result<()> {
    let (_, world) = world::replay(&futures::ports(None)[0])?;
    let base = Policy::default();
    let rows = river::run(&world, base)?;
    let barrier = river::run(
        &world,
        Policy {
            passage: false,
            ..base
        },
    )?;
    let degraded = river::run(
        &world,
        Policy {
            restore: false,
            ..base
        },
    )?;
    assert!(!rows[4].water.connected);
    assert!(rows[5].water.connected);
    assert!(rows[5].water.habitat > barrier[5].water.habitat);
    assert!(rows[5].water.habitat > degraded[5].water.habitat);
    assert!(rows.iter().any(|r| r.water.retained > 0));
    assert!(rows.iter().any(|r| r.water.released > 0));
    assert!(
        rows.iter()
            .any(|r| (r.votes[0].votes >= 3) != (r.votes[1].votes >= 3))
    );
    for (r, other) in rows.iter().zip(barrier) {
        assert_eq!(r.water.outlet, other.water.outlet);
        assert_eq!(r.steel, other.steel);
        assert_eq!(
            r.votes[0].costs.iter().sum::<u64>(),
            r.votes[1].costs.iter().sum::<u64>()
        );
    }
    assert!(
        river::run(
            &world,
            Policy {
                start: 2099,
                ..base
            }
        )
        .is_err()
    );
    let mut altered = rows;
    altered[12].water.outlet += 10;
    assert!(dst::futures::river_rows(&altered, &world).is_err());
    Ok(())
}

#[test]
fn advice_uses_public_plans_and_reproducible_counterexamples() -> Result<()> {
    let advice = atlas::advice(Pathway::Rise, Priority::Food, 32)?;
    assert_eq!(advice["paired"], 32);
    assert_eq!(advice["strategies"][0]["strategy"], "sufficiency");
    assert_eq!(advice["strategies"][0]["mean"]["foodMilliKt"], 0);
    let habitat = atlas::advice(Pathway::Rise, Priority::Habitat, 32)?;
    let ex = &habitat["strategies"][0]["counterexample"];
    assert_eq!(habitat["strategies"][0]["strategy"], "conservation");
    let seed: u32 = serde_json::from_value(ex["seed"].clone())?;
    let c = atlas::schedule(Pathway::Rise, seed, Strategy::Conservation);
    assert_eq!(
        c.plans,
        atlas::schedule(Pathway::Rise, seed + 1, Strategy::Conservation).plans
    );
    let (_, rows) = world::replay(&c)?;
    let alt: Strategy = serde_json::from_value(ex["alternative"].clone())?;
    let other = atlas::trial(Pathway::Rise, seed, alt)?.unwrap();
    assert_eq!(ex["metric"], "food");
    assert_eq!(ex["value"], Summary::from_rows(&rows).food_gap);
    assert_eq!(ex["better"], other.food);
    assert!(other.food < Summary::from_rows(&rows).food_gap);
    assert_eq!(dst::futures::atlas()?.len(), 32);
    assert!(atlas::advice(Pathway::Rise, Priority::Food, 0).is_err());
    Ok(())
}

#[test]
fn paired_weather_sweep_and_failure_reduction() -> Result<()> {
    let report = dst::futures::sweep(256)?;
    assert_eq!(report["infeasible"], json!([0, 0]));
    assert_eq!(
        ["less", "tie", "more"]
            .map(|k| report[k].as_u64().unwrap())
            .iter()
            .sum::<u64>(),
        256
    );
    let mut trace = dst::futures::record(7)?;
    dst::verify(&trace)?;
    assert!(dst::minimize(&trace).is_err());
    trace["years"][5]["steel"]["yard"] = json!(2_000);
    trace["years"][8]["water"]["outlet"] = json!(8_000);
    assert!(dst::verify(&trace).is_err());
    let reduced = dst::minimize(&trace)?;
    assert_eq!(reduced["index"], 5);
    assert!(reduced.to_string().len() < trace.to_string().len() / 10);
    assert!(
        dst::reproduce(&reduced)?["reproduced"]
            .as_str()
            .unwrap()
            .ends_with("years[5].steel.yard")
    );
    trace["model"] = json!("foreign");
    assert!(dst::minimize(&trace).is_err());
    Ok(())
}

#[test]
fn emissions_boundary_spends_each_reference_once() -> Result<()> {
    let audit = |v: Value| dst::futures::inventory(&serde_json::from_value::<Vec<_>>(v)?);
    let sample: Value = serde_json::from_str(include_str!("../spec/inventory-input.json"))?;
    let mut north = sample[0].clone();
    let row = audit(sample)?;
    assert_eq!(row[0]["reference"], 11500);
    assert_eq!(row[0]["outside"], 11486);
    assert_eq!(row[0]["carry"], 611800);
    assert_eq!(row[0]["accounted"], row[0]["available"]);
    assert_eq!(audit(json!([]))?[0]["outside"], 11496);
    north["actualTc"] = json!(0);
    assert_eq!(audit(json!([north]))?[0]["outside"], 11486);
    assert!(audit(json!([north, north])).is_err());
    north["id"] = json!("river-delta");
    assert!(audit(json!([north])).is_err());
    north["id"] = json!("new");
    north["referenceMtc"] = json!(11497);
    assert!(audit(json!([north])).is_err());
    north["referenceMtc"] = json!(1);
    north["actualTc"] = json!(u64::MAX);
    assert!(audit(json!([north])).is_err());
    Ok(())
}
