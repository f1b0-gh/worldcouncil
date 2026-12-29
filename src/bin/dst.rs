use serde_json::{Value, json};
use std::io::{self, BufRead, Read, Write};
use worldcouncil::{Error, dst};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let mut number = || args.next().ok_or(Error::Invalid("Missing argument"));
    let cmd = number()?;
    let mut stats = dst::Coverage::default();
    let value = match cmd.as_str() {
        "requests" => {
            let mut out = io::stdout().lock();
            for req in requests()? {
                writeln!(out, "{req}")?;
            }
            return Ok(());
        }
        "compare" => {
            let mut input = io::stdin().lock();
            let requests = requests()?;
            for (i, req) in requests.iter().enumerate() {
                let mut line = String::new();
                if input.by_ref().take(524289).read_line(&mut line)? == 0 || line.len() > 524288 {
                    return Err(Error::Replay(format!("missing or oversize reply {i}")).into());
                }
                let actual = serde_json::from_str(&line)?;
                let expected =
                    worldcouncil::protocol::handle(serde_json::from_value(req.clone())?)?;
                dst::compare(&expected, &actual, &format!("request {i}"))?;
            }
            if !input.fill_buf()?.is_empty() {
                return Err(Error::Replay("unexpected extra response".into()).into());
            }
            json!({"matched":requests.len()})
        }
        "handover" => serde_json::to_value(dst::handover()?)?,
        "climate" => serde_json::to_value(dst::climate_report()?)?,
        "world-report" => serde_json::to_value(worldcouncil::world::report::compare()?)?,
        "water-search" => serde_json::to_value(dst::water::search()?)?,
        "water" => dst::water::observations()?,
        "water-record" => {
            dst::world::record_edition(number()?.parse()?, worldcouncil::world::Edition::V3)?
        }
        "mandate" => dst::balance::mandate()?,
        "mandate-record" => {
            dst::world::record_edition(number()?.parse()?, worldcouncil::world::Edition::V2)?
        }
        "balance" => dst::balance::report()?,
        "optimize" => json!({"kind":"world","campaign":dst::search::optimize()?}),
        "depth" => dst::depth::study(number()?.parse()?)?,
        "world" => serde_json::to_value(dst::world::observations()?)?,
        "renewal" => dst::renewal::observations()?,
        "water-basin" => dst::renewal::sweep_for(400, worldcouncil::world::Edition::V3)?,
        "renewal-sweep" => dst::renewal::sweep(number()?.parse()?)?,
        "port-term" => dst::futures::port_term()?,
        "ports" => dst::futures::ports()?,
        "river" => serde_json::to_value(dst::futures::river()?)?,
        "atlas" => serde_json::to_value(dst::futures::atlas()?)?,
        "paired-sweep" => dst::futures::sweep(number()?.parse()?)?,
        "futures-record" => dst::futures::record(number()?.parse()?)?,
        "advice" => worldcouncil::futures::atlas::advice(
            worldcouncil::climate::Pathway::Rise,
            worldcouncil::futures::atlas::Priority::Food,
            number()?.parse()?,
        )?,
        "world-record" => dst::world::record(number()?.parse()?)?,
        "basin" => serde_json::to_value(dst::basin::observations()?)?,
        "basin-record" => dst::basin::record(number()?.parse()?)?,
        "basin-case" => {
            json!({"kind":"ecodyco","experiment":dst::basin::schedule(number()?.parse()?)})
        }
        "retry" => serde_json::to_value(dst::interruptions()?)?,
        "case" => dst::campaign(number()?.parse()?, &mut stats, true)?,
        "replay" | "minimize" | "reproduce" | "inventory" | "water-validate" | "validate" => {
            let mut data = Vec::new();
            io::stdin().take(1_048_577).read_to_end(&mut data)?;
            if data.len() > 1_048_576 {
                return Err(Error::Invalid("Trace too long").into());
            }
            let trace = serde_json::from_slice(&data)?;
            if cmd == "water-validate" {
                dst::water::validate(serde_json::from_value(trace)?)?
            } else if cmd == "validate" {
                let worldcouncil::protocol::Request::World {
                    campaign,
                    action: None,
                } = serde_json::from_value(trace)?
                else {
                    return Err(Error::Invalid("Supply a world journal without a draft").into());
                };
                dst::search::validate(&campaign)?
            } else if cmd == "inventory" {
                dst::futures::inventory(&serde_json::from_value::<Vec<_>>(trace)?)?
            } else {
                match cmd.as_str() {
                    "minimize" => dst::minimize(&trace)?,
                    "reproduce" => dst::reproduce(&trace)?,
                    _ => {
                        dst::verify(&trace)?;
                        json!({"matched":true})
                    }
                }
            }
        }
        "sweep" | "basin-sweep" | "world-sweep" => {
            let count: u32 = number()?.parse()?;
            if !(1..=65536).contains(&count) {
                return Err(Error::Invalid("Choose 1 to 65536 campaigns").into());
            }
            if cmd == "world-sweep" {
                for seed in 0..count {
                    dst::world::exercise(seed)
                        .map_err(|e| Error::Replay(format!("seed {seed}: {e}")))?;
                }
                json!({"worlds":count*3,"years":count*225,"regionYears":count*675})
            } else if cmd == "basin-sweep" {
                for seed in 0..count {
                    dst::basin::exercise(seed)
                        .map_err(|e| Error::Replay(format!("seed {seed}: {e}")))?;
                }
                json!({"campaigns":count,"years":count*75})
            } else {
                for seed in 0..count {
                    dst::campaign(seed, &mut stats, false)
                        .map_err(|e| Error::Replay(format!("seed {seed}: {e}")))?;
                }
                json!({"campaigns":count,"coverage":stats})
            }
        }
        _ => {
            return Err(Error::Invalid(
                "Expected handover, climate, retry, sweep COUNT, case SEED, replay, minimize, reproduce, inventory, basin, basin-case SEED, basin-record SEED, basin-sweep COUNT, world, world-report, balance, mandate, water, water-basin, water-search, water-validate, water-record SEED, mandate-record SEED, world-record SEED, world-sweep COUNT, depth COUNT, optimize, validate, renewal, renewal-sweep COUNT, port-term, ports, river, atlas, advice COUNT, paired-sweep COUNT, futures-record SEED, requests or compare",
            )
            .into());
        }
    };
    writeln!(io::stdout().lock(), "{value}")?;
    Ok(())
}

// Construct inputs only. Expected observations never enter the tested engine.
fn requests() -> worldcouncil::Result<Vec<Value>> {
    let mut cases = Vec::new();
    for (name, fixture, fields) in [
        (
            "opening",
            include_str!("../../tests/fixtures/opening.jsonl"),
            &["projects"][..],
        ),
        (
            "trace",
            include_str!("../../tests/fixtures/delta.jsonl"),
            &["commands"][..],
        ),
        (
            "heatTrace",
            include_str!("../../tests/fixtures/heatwave.jsonl"),
            &["commands", "seed"][..],
        ),
    ] {
        for line in fixture.lines() {
            let row: Value = serde_json::from_str(line)?;
            let mut req = json!({"kind":name});
            for key in fields {
                req[key] = row[key].clone();
            }
            cases.push(req);
        }
    }
    for seed in 1..=6 {
        let trace = dst::campaign(seed, &mut dst::Coverage::default(), true)?;
        let mut commands = Vec::new();
        for event in trace["events"]
            .as_array()
            .ok_or(Error::Invalid("Missing trace events"))?
        {
            commands.push(event["request"]["ticket"]["plan"].clone());
            cases.push(json!({"kind":"trace","scenario":trace["scenario"],"commands":commands}));
        }
    }
    cases.push(json!({"kind":"ecodyco","experiment":dst::basin::baseline()}));
    for seed in 0..6 {
        cases.push(json!({"kind":"ecodyco","experiment":dst::basin::schedule(seed)}));
    }
    let emissions: Vec<_> = (2025..2100)
        .map(|year| {
            json!({
                "year":year,"sectorMtc":if year==2025 {1600} else {0},"outsideMtc":8300
            })
        })
        .collect();
    cases.push(json!({"kind":"climateTrace","emissions":emissions}));
    cases.push(json!({"kind":"world"}));
    cases.push(json!({"kind":"world","campaign":worldcouncil::world::Campaign::default()}));
    for (i, pathway) in ["decline", "steady", "rise"].into_iter().enumerate() {
        cases.push(
            json!({"kind":"world","action":{"type":"example","pathway":pathway,"conserve":true}}),
        );
        let current = dst::world::record_edition(i as u32, worldcouncil::world::Edition::V2)?;
        cases.push(json!({"kind":"world","campaign":current["campaign"]}));
        let trace = dst::world::record(i as u32)?;
        cases.push(json!({"kind":"world","campaign":trace["campaign"]}));
    }
    cases.push(json!({"kind":"explore","task":{"type":"renewal","phase":"brief"}}));
    for side in 0..2 {
        for phase in ["vote", "review"] {
            cases
                .push(json!({"kind":"explore","task":{"type":"harbor","phase":phase,"side":side}}));
        }
        for phase in ["decision", "review"] {
            cases.push(
                json!({"kind":"explore","task":{"type":"renewal","phase":phase,"side":side}}),
            );
        }
        cases.push(json!({"kind":"explore","task":{"type":"ports","side":side}}));
    }
    cases.push(json!({"kind":"explore","task":{"type":"harbor","phase":"review","side":1,"answer":{"year":2086,"highlands":1015,"delta":797}}}));
    cases.push(serde_json::from_str(include_str!(
        "../../examples/early-restoration.json"
    ))?);
    for side in 0..2 {
        cases.push(json!({"kind":"explore","task":{"type":"renewal","edition":"v3","phase":"review","side":side}}));
        cases.push(json!({"kind":"explore","task":{"type":"harbor","edition":"v3","phase":"review","side":side,"answer":{"source":"highlands"}}}));
    }
    cases.push(json!({"kind":"world","campaign":{"edition":"v3","pathway":"rise","plans":[]},"action":{"type":"example","pathway":"rise","conserve":true}}));
    let c = worldcouncil::world::Campaign::default();
    cases.push(json!({"kind":"explore","task":{"type":"pin","position":{"campaign":c}}}));
    cases.push(
        json!({"kind":"explore","task":{"type":"river","position":{"campaign":c},
        "policy":worldcouncil::futures::river::Policy::default()}}),
    );
    cases
        .push(json!({"kind":"explore","task":{"type":"atlas","pathway":"rise","priority":"food"}}));
    cases.push(json!({"kind":"explore","task":{"type":"trial","pathway":"rise","strategy":"conservation","seed":7}}));
    Ok(cases)
}
