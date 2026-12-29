use serde_json::{Value, json};
use worldcouncil::{climate::Scenario, delta::*, heatwave, protocol::answer};

fn compare(source: &str, kind: &str, input: &[&str]) -> usize {
    let mut count = 0;
    for line in source.lines() {
        let expected: Value = serde_json::from_str(line).unwrap();
        let mut req = json!({"kind":kind});
        for name in input {
            req[name] = expected[name].clone();
        }
        let result = answer(req.to_string().as_bytes());
        assert_eq!(expected, result, "{kind} example {count}");
        count += 1;
    }
    count
}
#[test]
fn edition_one_traces() {
    assert_eq!(
        compare(include_str!("fixtures/delta.jsonl"), "trace", &["commands"]),
        40
    );
    assert_eq!(
        compare(
            include_str!("fixtures/opening.jsonl"),
            "opening",
            &["projects"]
        ),
        64
    );
}
#[test]
fn heatwave_every_prefix() {
    assert_eq!(
        compare(
            include_str!("fixtures/heatwave.jsonl"),
            "heatTrace",
            &["seed", "commands"]
        ),
        108
    );
    fn walk(
        seed: u32,
        path: &mut Vec<heatwave::Action>,
        cards: &mut std::collections::BTreeSet<String>,
    ) -> u32 {
        use heatwave::{Action, Phase, *};
        let (s, journal) = replay(seed, path).unwrap();
        assert_eq!(journal.len(), path.len());
        let r = s.resources().unwrap();
        for (row, n) in [
            (&r.money, 100000),
            (&r.copper, 12),
            (&r.crews, 2),
            (&r.carbon, 50),
        ] {
            assert_eq!(
                row.free + row.held + row.used + row.quarantined.unwrap_or_default(),
                n
            );
        }
        if s.phase == Phase::End {
            cards.insert(json!([s.coverage(), r.money.used, r.copper.free]).to_string());
            return 1;
        }
        let mut total = 0;
        for &a in s.phase.choices() {
            path.push(a);
            if a == Action::Both && s.finding != Some("pass") {
                assert!(replay(seed, path).is_err());
            } else {
                total += walk(seed, path, cards);
            }
            path.pop();
        }
        total
    }
    let mut cards = std::collections::BTreeSet::new();
    assert_eq!(walk(0, &mut vec![], &mut cards), 18);
    assert_eq!(walk(1, &mut vec![], &mut cards), 24);
    assert_eq!(cards.len(), 9);
    use heatwave::Action::*;
    let a = [Cold, Inspect, Lose, Stop];
    assert_eq!(
        heatwave::replay(0, &a).unwrap(),
        heatwave::replay(1, &a).unwrap()
    );
    assert!(heatwave::replay(1, &[Cold, Inspect, Lose, Recover, Recover]).is_err());
    assert!(heatwave::replay(1, &[Water, Backup, Withdraw, Send]).is_err());
}
#[test]
fn every_opening_policy() {
    let s = State::opening(Scenario::default()).unwrap();
    let mut counts = [0; 2];
    for mask in 0..64 {
        for mill in [Mill::Idle, Mill::Mine, Mill::Recycle] {
            for cap in [0, 4, 8] {
                for first in [First::Homes, First::Farms] {
                    let mut p = Plan {
                        projects: projects(mask),
                        policy: Policy { mill, cap, first },
                    };
                    let actual = s.plan(&p);
                    counts[usize::from(actual.is_err())] += 1;
                    assert_eq!(actual.is_ok(), s.cost(&p.projects).reasons.is_empty());
                    p.projects.reverse();
                    assert_eq!(actual.ok(), s.plan(&p).ok());
                    assert_eq!(s, State::opening(Scenario::default()).unwrap());
                }
            }
        }
    }
    assert_eq!(counts, [288, 864]);
}
#[test]
fn invalid_inputs() {
    for request in [
        json!({"kind":"open","editedWorld":{}}),
        json!({"kind":"open","save":"{}"}),
        json!({"kind":"heatTrace","seed":-1,"commands":[]}),
        json!({"kind":"trace","commands":[{"projects":["wind","wind"],"policy":Policy::default()}]}),
        json!({"kind":"trace","commands":[{"projects":[],"policy":{"mill":"mine","cap":9,"first":"homes"}}]}),
        json!({"kind":"trace","commands":vec![Plan::default();7]}),
    ] {
        assert!(
            answer(request.to_string().as_bytes())["error"].is_string(),
            "{request}"
        );
    }
}
