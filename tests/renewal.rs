use serde_json::{Value, json};
use worldcouncil::{Result, dst, protocol::answer};

fn explore(phase: &str, side: usize) -> Value {
    answer(
        json!({"kind":"explore","task":{"type":"renewal","phase":phase,"side":side}})
            .to_string()
            .as_bytes(),
    )
}

#[test]
fn the_opening_is_unspoiled_and_only_the_two_sides_are_accepted() {
    let opening = explore("brief", 0);
    assert_eq!(opening["view"]["renewal"]["expiry"], 2060);
    for field in ["years", "comparison", "summary", "campaign"] {
        assert!(opening["view"].get(field).is_none());
    }
    for (phase, side) in [("brief", 1), ("decision", 2), ("review", 2), ("unknown", 0)] {
        assert!(explore(phase, side)["error"].is_string());
    }
}

#[test]
fn the_complete_schedules_explain_a_real_recovery() -> Result<()> {
    let observed = dst::renewal::observations()?;
    let fixture: Value = serde_json::from_str(include_str!("../spec/renewal-case.json"))?;
    let incorrect: Value = serde_json::from_str(include_str!("../spec/wrong-renewal.json"))?;
    assert_eq!(observed, fixture);
    assert_ne!(observed, incorrect);
    for (phase, changes, habitat, gaps) in [
        ("decision", json!([2055]), json!([142, 155]), [0, 664]),
        ("review", json!([2075, 2080]), json!([155, 155]), [664, 0]),
    ] {
        for (i, gap) in gaps.into_iter().enumerate() {
            let v = &explore(phase, i)["view"];
            assert_eq!(v["edition"], "world-v2");
            if phase == "review" {
                assert_eq!(v["years"][50]["regions"][1]["port"], false);
                assert_eq!(v["years"][51]["regions"][1]["port"], i == 1);
                assert_eq!(
                    v["years"][51]["regions"][1]["land"]["wind"],
                    if i == 0 { 4000 } else { 3000 }
                );
            }
            assert_eq!(v["comparison"]["editable"], false);
            assert_eq!(v["comparison"]["decisions"], changes);
            assert_eq!(v["renewal"]["habitat"], habitat);
            assert_eq!(v["campaign"]["plans"].as_array().unwrap().len(), 15);
            assert_eq!(v["years"][54]["regions"][1]["foodGap"], gap);
            assert_eq!(v["summary"]["foodGap"], gap);
            assert_eq!(v["comparison"]["accounts"][i][54]["regions"][1]["gap"], gap);
        }
    }
    Ok(())
}

#[test]
fn the_weather_table_counts_refusals_separately_and_records_the_first_cause() -> Result<()> {
    let snapshot: Value = serde_json::from_str(include_str!("../spec/renewal-weather.json"))?;
    let trials = dst::renewal::sweep(400)?;
    assert_eq!(trials, snapshot);
    for key in ["renew", "restore", "reschedule", "adaptive"] {
        let t = &trials[key];
        let count = |field: &str| t[field].as_u64().unwrap();
        assert_eq!(count("clear") + count("gaps") + count("refused"), 400);
        assert_eq!(
            t["firstRefusals"].as_array().unwrap().len() as u64,
            count("refused")
        );
    }
    assert_eq!(
        trials["adaptive"]["firstHolds"],
        trials["reschedule"]["firstRefusals"]
    );
    assert_eq!(trials["adaptive"]["refused"], 0);
    assert!(dst::renewal::sweep(0).is_err());
    assert!(dst::renewal::sweep(4097).is_err());
    Ok(())
}
