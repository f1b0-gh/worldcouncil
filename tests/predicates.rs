//! Evaluate the complete scalar predicate vocabulary used by the public game
//! fixtures. This checks supplied observations, not the Atka compiler or proofs.
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use worldcouncil::{Result, dst};

#[derive(Deserialize, Debug, PartialEq, Eq, Clone, Copy)]
#[serde(untagged)]
enum Scalar {
    Flag(bool),
    Number(u64),
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Expr {
    Read(String),
    U64(u64),
    Eq(Box<[Expr; 2]>),
    Le(Box<[Expr; 2]>),
    Lt(Box<[Expr; 2]>),
    Not(Box<Expr>),
    All(Vec<Expr>),
    Any(Vec<Expr>),
}
type Row = BTreeMap<String, Scalar>;
impl Expr {
    fn holds(&self, row: &Row) -> bool {
        let Scalar::Flag(b) = self.eval(row) else {
            panic!("expected a boolean predicate")
        };
        b
    }
    fn eval(&self, row: &Row) -> Scalar {
        use Scalar::*;
        match self {
            Self::Read(field) => row[field],
            Self::U64(v) => Number(*v),
            Self::Eq(pair) => {
                let [a, b] = pair.each_ref().map(|x| x.eval(row));
                assert_eq!(std::mem::discriminant(&a), std::mem::discriminant(&b));
                Flag(a == b)
            }
            Self::Le(pair) | Self::Lt(pair) => {
                let [Number(a), Number(b)] = pair.each_ref().map(|x| x.eval(row)) else {
                    panic!("expected numbers")
                };
                Flag(if matches!(self, Self::Le(_)) {
                    a <= b
                } else {
                    a < b
                })
            }
            Self::Not(expr) => Flag(!expr.holds(row)),
            Self::Any(exprs) | Self::All(exprs) => {
                let all = matches!(self, Self::All(_));
                assert!(!exprs.is_empty());
                Flag(
                    exprs
                        .iter()
                        .map(|e| e.holds(row))
                        .fold(all, |a, b| if all { a && b } else { a || b }),
                )
            }
        }
    }
}

fn file(name: &str) -> Value {
    serde_json::from_slice(&std::fs::read(format!("spec/{name}.json")).unwrap()).unwrap()
}
fn check(name: &str, rows: Value, bad: Option<&str>) {
    let spec = file(name);
    assert_eq!(spec["profile"], "atka-obligations/2");
    let props = spec["properties"].as_object().unwrap();
    assert_eq!(props.len(), 1);
    let p = props.values().next().unwrap();
    assert_eq!(p["kind"], "invariant");
    let expr: Expr = serde_json::from_value(p["predicate"].clone()).unwrap();
    let evaluate = |data: Value| {
        let records: Vec<Row> = serde_json::from_value(data).unwrap();
        assert!(!records.is_empty());
        records
            .iter()
            .enumerate()
            .filter_map(|(i, r)| (!expr.holds(r)).then_some(i))
            .collect::<Vec<_>>()
    };
    assert!(evaluate(rows).is_empty(), "{name}");
    if let Some(changed) = bad {
        assert_eq!(evaluate(file(changed)), [0], "{name}");
    }
}

#[test]
fn public_contracts_accept_rust_observations_and_reject_negative_controls() -> Result<()> {
    check("edition1", json!(dst::handover()?), Some("wrong-vote"));
    check(
        "recovery",
        json!(dst::interruptions()?),
        Some("double-commit"),
    );
    check(
        "ecodyco",
        json!(dst::basin::observations()?),
        Some("wrong-carbon"),
    );
    check(
        "world",
        json!(dst::world::observations()?),
        Some("wrong-trade"),
    );
    check("water", dst::water::observations()?, Some("wrong-water"));
    check("mandate", dst::balance::mandate()?, None);
    check("ports", dst::futures::ports()?, Some("wrong-freight"));
    check(
        "port-term",
        dst::futures::port_term()?,
        Some("wrong-port-term"),
    );
    check(
        "renewal",
        dst::renewal::observations()?,
        Some("wrong-renewal"),
    );
    check("river", json!(dst::futures::river()?), None);
    check("atlas", json!(dst::futures::atlas()?), None);
    let inventory: Vec<_> = serde_json::from_value(file("inventory-input"))?;
    check("inventory", dst::futures::inventory(&inventory)?, None);
    check("depth", file("depth-case"), Some("wrong-depth"));
    Ok(())
}
