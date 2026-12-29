use worldcouncil::{
    Result,
    climate::Pathway,
    dst,
    world::{self, Campaign, Edition, Plan, Project},
};
#[test]
fn the_vote_reserves_water_before_irrigation_and_survives_maturity() -> Result<()> {
    for edition in [Edition::V1, Edition::V2, Edition::V3] {
        let mut c = Campaign {
            edition,
            plans: vec![
                Plan {
                    trade: true,
                    ..Plan::default()
                };
                15
            ],
            ..Campaign::default()
        };
        c.plans[0].projects[0] = Project::Restore;
        c.plans[1].projects[0] = Project::Restore;
        c.plans[3].projects[0] = Project::Expand;
        let (_, mut years) = world::replay(&c)?;
        dst::futures::routes(&c, &years)?;
        for (k, y) in years.iter().enumerate() {
            let a = y.regions[0];
            if edition == Edition::V3 {
                let water = a.restoration.unwrap();
                assert_eq!(water.requested, if (5..16).contains(&k) { 40 } else { 20 });
                assert_eq!(water.used, water.requested);
                assert!(a.irrigation_gl + water.used + a.ecological_gl <= a.river_gl);
            } else {
                assert!(a.restoration.is_none());
            }
        }
        let a = years[10].regions[0];
        let bonus = if edition == Edition::V3 { 100 } else { 200 };
        assert_eq!(
            a.river_gl + 100 * u64::from(a.drought + a.pressure()),
            1200 + bonus
        );
        if edition == Edition::V3 {
            years[0].regions[0].restoration.as_mut().unwrap().used = 0;
            assert!(dst::world::check(&c, &years).is_err());
        }
    }
    Ok(())
}

#[test]
fn basin_water_cost_changes_the_second_chance_but_not_the_opening() -> Result<()> {
    use serde_json::{Value, json};
    let explore = |task: Value| {
        worldcouncil::protocol::answer(json!({"kind":"explore","task":task}).to_string().as_bytes())
    };
    for (edition, expected) in [("v2", 0), ("v3", 43)] {
        let r = explore(json!({"type":"renewal","edition":edition,"phase":"review","side":1}));
        assert_eq!(r["view"]["summary"]["foodGap"], expected);
        assert_eq!(r["view"]["years"][74]["regions"][1]["foodGap"], expected);
        for source in ["highlands", "delta", "storage"] {
            let vote = explore(
                json!({"type":"harbor","phase":"review","side":1,"edition":edition,"answer":{"source":source}}),
            );
            assert_eq!(
                vote["view"]["comparison"]["check"]["source"],
                source == "highlands"
            );
            assert_eq!(vote["view"]["years"][61]["regions"][1]["foodGap"], 218);
        }
    }
    assert_eq!(
        dst::water::observations()?,
        serde_json::from_str::<Value>(include_str!("../spec/water-case.json"))?
    );
    assert_eq!(
        dst::renewal::sweep_for(400, Edition::V3)?,
        serde_json::from_str::<Value>(include_str!("../spec/water-weather.json"))?
    );
    Ok(())
}

#[test]
fn a_last_renewal_changes_the_verdict_in_both_editions() -> Result<()> {
    use world::view::{Action, view};
    for edition in [Edition::V2, Edition::V3] {
        let mut c = world::report::maintained_for(Pathway::Rise, true, edition)?;
        let result = view(c.clone(), None)?;
        let mut plan = c.plans.pop().unwrap();
        let preview = view(c.clone(), Some(Action::Preview { plan }))?;
        let basin = |v: &serde_json::Value| v["view"]["handover"]["regions"][1]["verdict"].clone();
        assert_eq!(basin(&result), "ready");
        assert_eq!(basin(&preview), basin(&result));
        plan.projects[1] = Project::Hold;
        assert_eq!(
            basin(&view(c.clone(), Some(Action::Preview { plan }))?),
            "fragile"
        );
        let idle = Campaign {
            edition,
            plans: vec![Plan::default(); 15],
            ..Campaign::default()
        };
        assert_eq!(basin(&view(idle, None)?), "rebuild");
    }
    Ok(())
}

#[test]
fn frozen_water_plans_replay_on_every_pathway() -> Result<()> {
    use serde_json::Value;
    let plans: Vec<Campaign> = serde_json::from_str(include_str!("../spec/water-plans.json"))?;
    let results: Value = serde_json::from_str(include_str!("../spec/water-results.json"))?;
    assert_eq!(plans.len(), 7);
    assert_eq!(results["start"], 90000);
    assert_eq!(results["seeds"], 2000);
    for (count, mut c) in plans.into_iter().enumerate() {
        assert_eq!(c.edition, Edition::V3);
        assert_eq!(
            c.plans
                .iter()
                .flat_map(|p| p.projects)
                .filter(|p| *p == Project::Restore)
                .count(),
            count
        );
        for (pathway, key) in [
            (Pathway::Decline, "decline"),
            (Pathway::Steady, "steady"),
            (Pathway::Rise, "rise"),
        ] {
            c.pathway = pathway;
            let (_, history) = world::replay(&c)?;
            dst::futures::routes(&c, &history)?;
            let report = world::report::Summary::from_rows(&history);
            let row = &results[key][count];
            assert_eq!(
                row["habitat"],
                history[74]
                    .regions
                    .iter()
                    .map(|r| r.habitat_score)
                    .sum::<u64>()
            );
            assert_eq!(row["food"], report.food_gap);
            assert_eq!(row["power"], report.power_gap);
            assert_eq!(row["fixedHolds"], 0);
            let number = |k: &str| row[k].as_u64().unwrap();
            assert!(number("strict") + number("refused") <= 2000);
            assert!(number("clearWithAllFields") <= number("clear"));
            assert!(number("strict") <= number("clear") && number("clear") <= 2000);
        }
    }
    Ok(())
}
