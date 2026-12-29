use serde_json::{Value, json};
use worldcouncil::{Result, dst, protocol::answer};

fn council(plans: Value, trade: bool) -> Value {
    let v = answer(br#"{"kind":"world"}"#);
    let mut draft = v["view"]["draft"].clone();
    draft["trade"] = json!(trade);
    let req = json!({"kind":"world","campaign":{"edition":"v2","pathway":"steady","plans":plans},
        "action":{"type":"preview","plan":draft}});
    answer(req.to_string().as_bytes())["view"].take()
}

#[test]
fn the_caretaker_report_distinguishes_the_adopted_term_from_a_preview() {
    let start = council(json!([]), false);
    assert_eq!(start["briefing"]["draft"]["year"], 2025);
    assert!(start["briefing"]["adopted"].is_null());
    let idle = &start["draft"];
    let next = council(json!([idle]), true);
    let brief = &next["briefing"];
    assert_eq!(brief["adopted"], start["briefing"]["draft"]);
    let basin = &brief["adopted"]["regions"][1];
    assert_eq!(basin["severe"], 5);
    assert_eq!(basin["caretaker"], true);
    assert_eq!(basin["capacity"], 0);
    assert_eq!(basin["food"], 5154);
    let sum: u64 = brief["adopted"]["regions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["food"].as_u64().unwrap())
        .sum();
    assert_eq!(sum, start["council"]["foodGap"]);
    let future = &brief["draft"]["regions"][1];
    assert_eq!(future["caretaker"], false);
    assert!(future["capacity"].as_u64().unwrap() >= 1000);
    assert!(future["imports"].as_u64().unwrap() > 0);
    let again = council(json!([idle, next["draft"]]), false);
    assert_eq!(brief["draft"], again["briefing"]["adopted"]);
    assert_eq!(again["year"], 2035);
}

#[test]
fn depth_study_pairs_councils_and_records_the_value_of_hindsight() -> Result<()> {
    for n in [0, 4097] {
        assert!(dst::depth::study(n).is_err());
    }
    let v = dst::depth::study(8)?;
    assert_eq!(v["councils"].as_array().unwrap().len(), 15);
    assert_eq!(v["observations"][0]["seeds"], 8);
    assert_eq!(v["observations"][0]["changes"], 120);
    assert!(
        v["observations"][0]["oracle"].as_u64().unwrap()
            >= v["observations"][0]["best"].as_u64().unwrap()
    );
    assert_eq!(v, dst::depth::study(8)?);
    Ok(())
}

#[test]
fn matched_seasons_account_for_recovery_and_limits_of_the_exercise() -> Result<()> {
    let study = dst::depth::study(400)?;
    let observed: Value = serde_json::from_str(include_str!("../spec/depth-case.json"))?;
    let wrong: Value = serde_json::from_str(include_str!("../spec/wrong-depth.json"))?;
    assert_eq!(study["observations"], observed);
    assert!(wrong[0]["oracle"].as_u64() < wrong[0]["best"].as_u64());
    let row = &observed[0];
    let count = |key: &str| row[key].as_u64().unwrap();
    assert_eq!(
        count("seeds"),
        count("neither") + count("both") + count("portOnly") + count("windOnly")
    );
    let policies = study["policies"].as_array().unwrap();
    let policy = |key: &str| policies.iter().find(|p| p["name"] == key).unwrap();
    for (key, clear) in [
        ("windFirst", count("both") + count("windOnly")),
        ("portFirst", count("both") + count("portOnly")),
        ("maintain", 400),
    ] {
        assert_eq!(policy(key)["record"]["clear"], clear);
    }
    assert_eq!(policy("windFirst")["dominatedBy"], json!(["portFirst"]));
    assert_eq!(policy("maintain")["record"]["amended"], 3);
    assert_eq!(policy("portFirst")["record"]["transitionWins"], 202);
    assert_eq!(study["hindsightHabitatOnClearSeeds"], 61384);
    let mut inert = 0;
    for (i, council) in study["councils"].as_array().unwrap().iter().enumerate() {
        assert_eq!(council["year"], 2025 + i * 5);
        let probes = council["changes"].as_array().unwrap();
        assert_eq!(probes.len(), 8);
        for p in probes {
            assert!(p["lost"].as_u64() <= p["changed"].as_u64());
            assert!(p["changed"].as_u64().unwrap() <= count("probeSeeds"));
            inert += usize::from(p["changed"] == 0);
        }
    }
    assert_eq!(inert, 12);
    Ok(())
}
