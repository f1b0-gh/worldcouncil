//! Same transitions as the UI. The schedule and balance oracle live outside
//! the production model. A seed expands to a complete, editable input history.
use crate::{
    Error, Result,
    climate::{Climate, Pathway},
    draw,
    ecodyco::{self, Economy, Experiment, Period, Policy, Sheet, Year},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

pub const CASE: &str = "ecodyco.annual_v1";

pub fn baseline() -> Experiment {
    Experiment {
        pathway: Pathway::Steady,
        economy: Economy::Solow,
        periods: vec![Period {
            years: 75,
            policy: Policy::default(),
        }],
    }
}

pub fn schedule(seed: u32) -> Experiment {
    let pathway = match seed % 3 {
        0 => Pathway::Decline,
        1 => Pathway::Steady,
        _ => Pathway::Rise,
    };
    let economy = if seed.is_multiple_of(2) {
        Economy::Solow
    } else {
        Economy::Constant
    };
    let periods = (0..15)
        .map(|i| {
            let setting = |stream, max| match draw(seed, stream, i) % 8 {
                0 => 0,
                1 => max,
                _ => draw(seed, stream + 1, i) % (max + 1),
            };
            Period {
                years: 5,
                policy: Policy {
                    gas_limit: setting(0x45430000, 24),
                    recycle_pct: setting(0x45430002, 100),
                    hydro_pct: setting(0x45430004, 100),
                },
            }
        })
        .collect();
    Experiment {
        pathway,
        economy,
        periods,
    }
}

fn ledger(s: Sheet, opening: (u64, u64, u64)) -> bool {
    let (h, r, l) = opening;
    s.end.high + s.gross == h + s.recovered + s.regenerated
        && s.end.ready + s.used == r + s.extracted
        && s.end.low + s.regenerated + s.recovered == l + s.loss + s.used
        && s.gross == s.loss + s.extracted
        && s.extracted <= s.capacity
        && s.regenerated + s.recovered <= l
}

pub fn check(rows: &[Year], pathway: Pathway) -> Result<()> {
    let mut before = [
        (770000, 3000, 27000),
        (1120000, 3000, 77000),
        (1720000, 4000, 76000),
    ];
    let (mut stored, mut burned, mut reported, mut carbon, mut waste) = (0, 0, 0, 296800, 0);
    let mut climate = Climate::default();
    for (i, y) in rows.iter().enumerate() {
        let year = 2025 + i as u32;
        let h = y.hydro;
        let c = y.weather.climate;
        let p = y.produced;
        let sheets = [y.metal, y.timber, y.gas];
        burned += y.gas.used;
        reported += c.sector.value();
        carbon += c.sector.value() + pathway.outside(year)?;
        if y.weather.year != year
            || h.pressure != climate.pressure()
            || h.stored != stored
            || stored + h.generated + y.gas.used
                != h.spilled + h.remaining + 3 * p.housing + 4 * p.transit + y.metal.recovered
            || h.used + h.remaining + h.spilled != stored + h.generated
            || h.remaining > 5000
            || y.gas.used > u64::from(y.policy.gas_limit) * 1000
            || y.metal.used != p.housing + 2 * p.transit
            || y.timber.used != 2 * p.housing + p.transit
            || y.recycling_request != waste * u64::from(y.policy.recycle_pct) / 100
            || y.metal.recovered > y.recycling_request
            || y.recycling_power != y.metal.recovered
            || p.housing > y.request.housing
            || p.transit > y.request.transit
            || burned != y.combustion
            || reported != burned / 10
            || y.carbon_remainder != burned % 10
            || c.accounted_mtc() != carbon
            || c.cumulative_mtc() + 296800 != carbon
            || !sheets.into_iter().zip(before).all(|(s, b)| ledger(s, b))
        {
            return Err(Error::Replay(format!("basin year {year}")));
        }
        before = sheets.map(|s| (s.end.high, s.end.ready, s.end.low));
        stored = h.remaining;
        waste = y.metal.loss + y.metal.used;
        climate = c;
    }
    Ok(())
}

pub fn exercise(seed: u32) -> Result<()> {
    let input = schedule(seed);
    let rows = ecodyco::replay(&input)?;
    if rows.len() != 75 {
        return Err(Error::Balance("basin horizon"));
    }
    check(&rows, input.pathway)?;
    // Splitting the same policy into individual annual commands must leave
    // every observation unchanged, including lagged controllers and fractions.
    let mut split = input;
    split.periods = split
        .periods
        .iter()
        .flat_map(|p| {
            std::iter::repeat_n(
                Period {
                    years: 1,
                    policy: p.policy,
                },
                p.years as usize,
            )
        })
        .collect();
    let repeated = ecodyco::replay(&split)?;
    if rows != repeated {
        return super::compare(&json!(rows), &json!(repeated), "ecodyco");
    }
    Ok(())
}

/// Record every operation and observation of the pure basin model. Bind
/// the case to the code that updates the stocks, climate and demand.
pub fn record(seed: u32) -> Result<Value> {
    let experiment = schedule(seed);
    let years = ecodyco::replay(&experiment)?;
    let model = Sha256::digest(crate::v1_text(concat!(
        include_str!("../ecodyco/mod.rs"),
        include_str!("../ecodyco/stock.rs"),
        include_str!("../ecodyco/economy.rs"),
        include_str!("../climate.rs"),
    )));
    let spec = Sha256::digest(include_bytes!("../../spec/ecodyco.json"));
    Ok(json!({
        "version":1,"case":CASE,"seed":seed,"generator":"splitmix64-v1","scheduler":1,
        "model":hex::encode(model),"spec":hex::encode(spec),
        "experiment":experiment,"years":years
    }))
}

pub fn observations() -> Result<Vec<Value>> {
    let rows = ecodyco::replay(&baseline())?;
    let (mut burned, mut sector, mut carbon, mut pressure) = (0, 0, 296800, 0);
    let mut result = Vec::with_capacity(rows.len());
    for y in rows {
        let c = y.weather.climate;
        let h = y.hydro;
        burned += y.gas.used;
        sector += c.sector.value();
        carbon += c.outside.value() + c.sector.value();
        result.push(json!({
            "year": y.weather.year,
            "metal": y.metal.end.total(), "timber": y.timber.end.total(), "gas": y.gas.end.total(),
            "powerIn": h.stored + h.generated + y.gas.used,
            "powerOut": h.remaining + h.spilled + y.produced.ingredients().power + y.recycling_power,
            "storage": h.remaining, "burn": y.gas.used, "limit": y.policy.gas_limit * 1000,
            "useful": y.produced.total(), "requested": y.request.total(),
            "recovery": y.metal.recovered, "recoveryPower": y.recycling_power,
            "combustion": burned, "reported": sector * 10 + y.carbon_remainder,
            "carbon": carbon, "accounted": c.accounted_mtc(),
            "heat": h.pressure, "openingPressure": pressure
        }));
        pressure = c.pressure();
    }
    Ok(result)
}
