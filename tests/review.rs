use serde_json::{Value, json};
use worldcouncil::{
    Result,
    climate::Pathway,
    dst,
    protocol::answer,
    world::{Campaign, Project, report, view},
};

fn request(task: Value) -> Value {
    answer(json!({"kind":"explore","task":task}).to_string().as_bytes())
}

#[test]
fn the_2075_vote_changes_service_in_2080_and_reroutes_food_in_2086() -> Result<()> {
    let observed = dst::futures::port_term()?;
    assert_eq!(
        observed,
        serde_json::from_str::<Value>(include_str!("../spec/port-term-case.json"))?
    );
    let vote = request(json!({"type":"harbor","phase":"vote","side":0}));
    assert_eq!(vote["view"]["portVote"]["cost"], 500);
    assert_eq!(vote["view"]["portVote"]["expiry"], 2080);
    assert!(vote["view"]["portVote"]["withoutPort"].is_null());
    let skip = request(json!({"type":"harbor","phase":"vote","side":1}));
    assert_eq!(skip["view"]["portVote"]["withoutPort"]["firstGap"], 2079);
    for side in 0..2 {
        let v = &request(json!({"type":"harbor","phase":"review","side":side,
            "answer":{"year":2086,"highlands":1015,"delta":797}}))["view"];
        assert_eq!(v["edition"], "world-v2");
        assert_eq!(v["comparison"]["decisions"], json!([2075]));
        assert_eq!(
            v["comparison"]["check"],
            json!({"year":true,"highlands":true,"delta":true})
        );
        assert_eq!(v["years"][55]["regions"][1]["port"], side == 0);
        assert_eq!(v["years"][61]["regions"][1]["foodGap"], side * 218);
    }
    let wrong = request(
        json!({"type":"harbor","phase":"review","side":0,"answer":{"year":2086,"highlands":218,"delta":0}}),
    );
    assert_eq!(
        wrong["view"]["comparison"]["check"],
        json!({"year":true,"highlands":false,"delta":false})
    );
    for phase in ["vote", "review"] {
        assert!(request(json!({"type":"harbor","phase":phase,"side":2}))["error"].is_string());
    }
    Ok(())
}

#[test]
fn handover_counts_mature_land_and_renewals_even_when_the_last_harvest_matches() -> Result<()> {
    let mut c = report::maintained(Pathway::Rise, true)?;
    let v = &view::view(c.clone(), None)?["view"];
    let mut last = c.plans.pop().unwrap();
    let preview = view::view(c.clone(), Some(view::Action::Preview { plan: last }))?;
    assert_eq!(
        v["handover"]["regions"],
        preview["view"]["handover"]["regions"]
    );
    assert_eq!(v["handover"]["adopted"], true);
    assert_eq!(preview["view"]["handover"]["adopted"], false);
    assert_eq!(v["years"].as_array().unwrap().len(), 75);
    last.projects = [Project::Hold; 3];
    let idle = view::view(c.clone(), Some(view::Action::Preview { plan: last }))?;
    for i in 0..3 {
        let r = &v["handover"]["regions"][i];
        let earlier = &idle["view"]["handover"]["regions"][i];
        assert_eq!(
            r["works"].as_array().unwrap().len(),
            earlier["works"].as_array().unwrap().len() + 1
        );
        assert_eq!(r["works"][4]["age"], 5);
        assert_eq!(r["works"][4]["expires"], 2125);
        for key in ["support", "grain", "metal", "timber", "fuel"] {
            assert_eq!(r[key], v["years"][74]["regions"][i][key]);
        }
    }
    last.projects[2] = Project::Restore;
    let field = view::view(c, Some(view::Action::Preview { plan: last }))?;
    assert_eq!(
        field["view"]["years"][74]["regions"][2]["land"]["restoring"],
        1000
    );
    assert_eq!(field["view"]["handover"]["regions"][2]["habitat"], 6000);
    Ok(())
}

fn frozen() -> Campaign {
    serde_json::from_value(
        serde_json::from_str::<Value>(include_str!("../examples/early-restoration.json")).unwrap()
            ["campaign"]
            .take(),
    )
    .unwrap()
}

#[test]
fn validate_the_frozen_journal_against_unseen_weather() -> Result<()> {
    let mut c = frozen();
    let actual = dst::search::validate(&c)?;
    assert_eq!(
        actual,
        serde_json::from_str::<Value>(include_str!("../spec/search-results.json"))?
    );
    for key in ["maintenance", "candidate"] {
        let t = &actual[key]["strict"];
        let count = |field: &str| t[field].as_u64().unwrap();
        assert_eq!(count("clear") + count("refused") + count("gaps"), 2000);
    }
    c.weather_seed = Some(50000);
    assert!(dst::search::validate(&c).is_err());
    c.weather_seed = None;
    c.plans.pop();
    assert!(dst::search::validate(&c).is_err());
    Ok(())
}

#[test]
#[ignore = "full deterministic training run, use release mode"]
fn optimize_without_reading_the_validation_results() -> Result<()> {
    assert_eq!(dst::search::optimize()?, frozen());
    Ok(())
}

#[test]
fn the_second_delta_field_trades_early_grain_for_late_water() -> Result<()> {
    for restore in [true, false] {
        let mut c = frozen();
        assert_eq!(c.plans[4].projects[0], Project::Restore);
        if !restore {
            c.plans[4].projects[0] = Project::Hold;
        }
        let (_, fixed) = worldcouncil::world::replay(&c)?;
        dst::futures::routes(&c, &fixed)?;
        let delta = |year: usize| fixed[year - 2025].regions[0];
        let late = delta(2089);
        let expected = if restore {
            (3780, 8000, 700, 3870)
        } else {
            (4173, 7000, 600, 3498)
        };
        assert_eq!(
            (
                delta(2049).harvest,
                late.land.habitat,
                late.river_gl,
                late.harvest
            ),
            expected
        );
        // End at 2089, before the next council can refuse the planned wind site.
        c.weather_seed = Some(50002);
        c.plans.truncate(13);
        let (_, rows) = worldcouncil::world::replay(&c)?;
        let last = rows.last().unwrap();
        assert_eq!(last.weather.year, 2089);
        assert!(rows[..64].iter().all(|y| y.food_gap() + y.power_gap() == 0));
        assert_eq!(last.regions[1].food_gap, if restore { 0 } else { 45 });
    }
    Ok(())
}
