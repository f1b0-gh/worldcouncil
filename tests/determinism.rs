use serde_json::{Value, json};
use worldcouncil::{
    Error,
    climate::{Pathway, Scenario},
    delta::*,
    dst::*,
    session::*,
};

#[test]
fn atka_observations() {
    let cases: Value = serde_json::from_str(include_str!("../spec/handover.json")).unwrap();
    assert_eq!(json!(handover().unwrap()), cases);
    let recovery: Value = serde_json::from_str(include_str!("../spec/interruptions.json")).unwrap();
    assert_eq!(json!(interruptions().unwrap()), recovery);
}
#[test]
fn deterministic_campaigns() {
    let mut stats = Coverage::default();
    for seed in 0..256 {
        campaign(seed, &mut stats, false).unwrap_or_else(|e| panic!("seed {seed}: {e}"));
    }
    assert!(
        stats.storage_failures > 0
            && stats.late_previews > 0
            && stats.restorations > 0
            && stats.refusals > 0
            && stats.heat_changes > 0
    );
    assert!(stats.retirements > 0 && stats.recoveries > 0 && stats.shortages > 0);
}
#[test]
fn detect_divergent_replay() {
    let trace = campaign(6, &mut Coverage::default(), true).unwrap();
    verify(&trace).unwrap();
    let mut changed = trace.clone();
    changed["events"][2]["observations"]["years"][1]["foodGap"] = json!(123);
    assert!(
        verify(&changed)
            .unwrap_err()
            .to_string()
            .contains("events[2].observations.years[1].foodGap")
    );
    let mut missing = trace.clone();
    missing["events"].as_array_mut().unwrap().remove(0);
    assert!(verify(&missing).is_err());
    let mut extra = trace.clone();
    extra["events"].as_array_mut().unwrap().push(json!({}));
    assert!(verify(&extra).is_err());
}

fn step(s: &Session, event: Event) -> Session {
    match s.step(event).unwrap() {
        Transition::Ready(next) => next,
        Transition::Store(w) => w.finish(true).unwrap(),
    }
}

#[test]
fn stale_preview_cannot_commit_and_undo_preserves_weather() {
    let scenario = Scenario {
        pathway: Pathway::Decline,
        horizon: 2100,
        weather_seed: Some(63),
    };
    let start = step(&Session::load(None).unwrap(), Event::Restart { scenario });
    let wind = Event::Toggle {
        project: Project::Wind,
    };
    let draft = step(&start, wind.clone());
    let ticket = draft.ticket().unwrap();
    let newer = step(&draft, wind.clone());
    assert_eq!(newer.save, start.save);
    assert!(matches!(
        newer.step(Event::Adopt {
            ticket: ticket.clone()
        }),
        Err(Error::Stale)
    ));
    let draft = step(&newer, wind);
    assert!(matches!(
        draft.step(Event::Adopt { ticket }),
        Err(Error::Stale)
    ));
    assert!(
        draft
            .step(Event::Toggle {
                project: Project::Recover
            })
            .is_err()
    );
    let event = Event::Adopt {
        ticket: draft.ticket().unwrap(),
    };
    let committed = step(&draft, event.clone());
    let reopened = step(&committed, Event::Undo);
    assert_eq!(
        reopened.view().unwrap()["years"],
        draft.view().unwrap()["years"]
    );
    assert_eq!(
        reopened.ticket().unwrap().plan,
        draft.ticket().unwrap().plan
    );
    assert!(matches!(reopened.step(event), Err(Error::Stale)));
    let new = step(
        &reopened,
        Event::Adopt {
            ticket: reopened.ticket().unwrap(),
        },
    );
    assert_eq!(
        new.save.current().unwrap(),
        committed.save.current().unwrap()
    );
    let mut bad = serde_json::to_value(&new.save).unwrap();
    bad["engine"] = json!("another-version");
    assert!(matches!(
        Session::load(Some(&bad.to_string())),
        Err(Error::Version)
    ));
}
#[test]
fn two_inherited_ecosystems() {
    for (count, gap) in [(1, 2), (2, 5)] {
        let mut s = State::opening(Scenario::default()).unwrap();
        let policy = Policy {
            mill: Mill::Recycle,
            ..Default::default()
        };
        for i in 0..2 {
            s = s
                .plan(&Plan {
                    projects: projects(if i < count { 3 } else { 1 }),
                    policy,
                })
                .unwrap()
                .end;
        }
        let next = s
            .plan(&Plan {
                projects: projects(1),
                policy,
            })
            .unwrap();
        assert_eq!(next.end.food_gap - s.food_gap, gap);
    }
}

#[test]
fn adoption_recorded_before_the_rename_still_recovers_once() {
    // The first committed journal from the original release's DST case 7.
    let save = json!({
        "engine": "0.1.0", "rules": 1, "sequence": 1,
        "content": "17be1d5255a8e5b3bf8c0dd60e538351a7874cf6788575b8876636ce44038fdc",
        "scenario": {"pathway":"legacy", "horizon":2055, "weatherSeed":null},
        "history": [{
            "id": 1, "revision": 3,
            "parent": "730b854604bd17b076e3abd1faa15e29dd38ecba4e09a7d151c041c0483dc8a4",
            "plan": {"projects":["restore","homes"], "policy":{"mill":"mine","cap":0,"first":"farms"}}
        }]
    });
    let ticket: Ticket = serde_json::from_value(save["history"][0].clone()).unwrap();
    let loaded = Session::load(Some(&save.to_string())).unwrap();
    let resumed = loaded.clone().resume(&ticket).unwrap();
    let Transition::Ready(retried) = resumed.step(Event::Adopt { ticket }).unwrap() else {
        panic!("retry attempted another write");
    };
    assert_eq!(retried, loaded);
    assert_eq!(retried.save.current().unwrap().year, 2030);
}

#[test]
fn reload_uses_the_same_edited_ticket_before_and_after_commit() {
    use worldcouncil::protocol::answer;
    let call = |value: Value| answer(value.to_string().as_bytes());
    let mut shown = call(json!({"kind":"open"}));
    for project in ["wind", "wind", "restore", "wind"] {
        shown = call(
            json!({"kind":"delta","state":shown["state"],"event":{"type":"toggle","project":project}}),
        );
    }
    let proposal = call(json!({"kind":"delta","state":shown["state"],
        "event":{"type":"adopt","ticket":shown["view"]["ticket"]}}));
    assert!(proposal["view"].is_null());
    let failed = call(json!({"kind":"finish","pending":proposal["pending"],"committed":false}));
    assert!(failed["error"].is_string());
    let before = call(json!({"kind":"open","retry":proposal["retry"]}));
    assert_eq!(before, proposal);
    let after = call(json!({"kind":"open","save":proposal["write"],"retry":proposal["retry"]}));
    assert!(after["write"].is_null());
    assert_eq!(after["view"]["start"]["year"], 2030);
    let ok = call(json!({"kind":"finish","pending":proposal["pending"],"committed":true}));
    assert_eq!(ok, after);
    assert_eq!(ok["view"]["archive"][0]["years"], shown["view"]["years"]);
}

#[test]
fn climate_uses_one_pressure_rule_with_fixed_weather() {
    let rows = climate_report().unwrap();
    let expected = [
        (545, 89),
        (548, 79),
        (2258, 519),
        (548, 91),
        (2258, 616),
        (551, 91),
        (2261, 653),
    ];
    assert_eq!(rows.len(), expected.len());
    for (row, (food, power)) in rows.iter().zip(expected) {
        assert_eq!(row["food"], food);
        assert_eq!(row["power"], power);
        if row["pathway"] != "legacy" {
            assert_eq!(row["divergence"], 2031);
            let c = &row["climate"];
            let total = ["persistent", "slow", "fast", "sink"]
                .map(|k| c[k].as_u64().unwrap())
                .iter()
                .sum::<u64>();
            assert_eq!(total, 296800 + c["emissions"].as_u64().unwrap());
        }
    }
}
