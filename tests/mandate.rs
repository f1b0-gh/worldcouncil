use serde_json::{Value, json};
use worldcouncil::{
    Error, Result,
    climate::Pathway,
    dst,
    protocol::answer,
    world::{
        Campaign, Edition, Plan,
        Project::*,
        World, replay,
        report::{self, Summary},
    },
};

#[test]
fn the_published_mandate_case_comes_from_the_game() -> Result<()> {
    let fixture: Value = serde_json::from_str(include_str!("../spec/mandate-case.json"))?;
    assert_eq!(dst::balance::mandate()?, fixture);
    let r = &fixture[0];
    assert_eq!(
        (r["share"].as_u64(), r["conserve"].as_u64()),
        (Some(1), Some(2))
    );
    assert!(r["crisis"].as_u64().unwrap() >= 3 && r["canBuild"] == 0);
    for k in ["restored", "expired", "renewed"] {
        assert_eq!(r[k], true);
    }
    assert_eq!(r["opening"], 1370000);
    assert!((260000..=280000).contains(&r["rise"].as_i64().unwrap()));
    Ok(())
}

#[test]
fn caretaker_is_local_and_temporary() -> Result<()> {
    let w = World::open(Pathway::Steady, None, Edition::V2)?;
    let (crisis, rows) = w.council(Plan::default())?;
    assert_eq!(rows[4].regions[1].capacity, 0);
    let [delta, basin, _] = crisis.regions();
    assert!(delta.allows(Canals) && basin.caretaker() && !basin.allows(Canals));
    let mut relief = Plan {
        trade: true,
        projects: [Canals, Seeds, Hold],
        ..Plan::default()
    };
    assert!(matches!(crisis.council(relief), Err(Error::Refused(_))));
    relief.projects[1] = Hold;
    let (recovered, period) = crisis.council(relief)?;
    assert!(recovered.regions()[1].allows(Seeds));
    assert!(period[4].regions[1].capacity >= 1000);
    let (end, years) = replay(&Campaign {
        plans: vec![Plan::default(); 15],
        ..Campaign::current()
    })?;
    assert_eq!(years.last().unwrap().regions[1].support, 0);
    assert!(end.regions()[1].caretaker());
    Ok(())
}

#[test]
fn wind_returns_land_and_last_grain_is_consumed_once() -> Result<()> {
    let mut input = Campaign {
        plans: vec![
            Plan {
                trade: true,
                sufficiency: true,
                ..Plan::default()
            };
            15
        ],
        ..Campaign::current()
    };
    input.plans[0].projects = [Wind, Hold, Granary];
    let (_, y) = replay(&input)?;
    assert_eq!(
        y[29].regions[0].land.wind,
        y[30].regions[0].land.wind + 1000
    );
    assert_eq!(y[0].regions[0].land, y[30].regions[0].land);
    assert!(y[29].regions[2].remaining > 0);
    assert_eq!(y[30].regions[2].stored, y[29].regions[2].remaining);
    assert_eq!(y[31].regions[2].stored, 0);
    assert!(
        y[29]
            .regions
            .iter()
            .all(|r| r.support < 40 && r.capacity <= 1000)
    );
    dst::world::check(&input, &y)
}

#[test]
fn maintenance_keeps_a_feasible_path_but_the_old_recipe_fails() -> Result<()> {
    for path in [Pathway::Steady, Pathway::Rise] {
        let witness = report::maintained(path, true)?;
        let (_, mut years) = replay(&witness)?;
        assert_eq!(Summary::from_rows(&years).first_gap, None);
        dst::world::check(&witness, &years)?;
        years[40].regions[0].support += 1;
        assert!(dst::world::check(&witness, &years).is_err());
        let recipe = Campaign {
            edition: Edition::V2,
            ..report::strategy(path, 1)
        };
        let (_, idle) = replay(&recipe)?;
        assert!(Summary::from_rows(&idle).food_gap > 0);
        let mut held = witness;
        for plan in &mut held.plans[6..] {
            plan.projects = [Hold; 3];
        }
        let (_, held) = replay(&held)?;
        assert!(Summary::from_rows(&held).food_gap > 0);
    }
    Ok(())
}

#[test]
fn editions_are_never_silently_exchanged() -> Result<()> {
    let ask = |v: Value| answer(v.to_string().as_bytes());
    let current = ask(json!({"kind":"world"}));
    assert_eq!(current["view"]["campaign"]["edition"], "v2");
    let old = json!({"pathway":"steady","plans":[]});
    let prior = ask(json!({"kind":"world","campaign":old}));
    assert_eq!(prior["view"]["edition"], "world-v1");
    assert!(prior["view"]["campaign"].get("edition").is_none());
    let mixed = ask(
        json!({"kind":"explore","task":{"type":"branch","side":1,"pair":[{"campaign":old},{"campaign":Campaign::current()}]}}),
    );
    assert!(mixed["error"].is_string());
    let mut record = dst::world::record_edition(7, Edition::V2)?;
    dst::verify(&record)?;
    record["campaign"]["edition"] = json!("v1");
    assert!(dst::verify(&record).is_err());
    Ok(())
}
