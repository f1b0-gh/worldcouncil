use serde_json::{Value, json};
use worldcouncil::{
    Result,
    climate::{self, Climate, Emissions, Pathway},
    dst::basin,
    ecodyco::{self, Basin, Economy, Goods, Policy},
    protocol::answer,
};

#[test]
fn climate_trace_matches_independent_heat_integration() -> Result<()> {
    // Use real-valued heat integration on the same integer atmospheric
    // transfers. Quantizing the ppm and each heat flux causes a small drift.
    for pathway in [Pathway::Decline, Pathway::Steady, Pathway::Rise] {
        let inputs = (2025..2100)
            .map(|year| {
                Ok(Emissions {
                    year,
                    sector_mtc: if year == 2025 { 1600 } else { 0 },
                    outside_mtc: pathway.outside(year)?,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        let (mut air, mut slow, mut fast, mut sink) = (296800, 154800, 42000, 0);
        let (mut surface, mut deep) = (1.2, 0.3);
        let mut delta = Climate::default();
        for (row, input) in climate::replay(&inputs)?.iter().zip(inputs) {
            let e = input.sector_mtc + input.outside_mtc;
            let loss = slow / 150 + fast / 20;
            air = air + e - loss;
            sink += loss;
            slow = slow - slow / 150 + 3 * e / 10;
            fast = fast - fast / 20 + e - e / 5 - 3 * e / 10;
            let ppm = 280.0 + air as f64 / 2120.0;
            let exchange = 0.7 * (surface - deep);
            surface += (5.35 * (ppm / 280.0).ln() + 0.5 - 1.2 * surface - exchange) / 8.;
            deep += exchange / 100.;
            assert_eq!(row.climate.accounted_mtc(), air + sink);
            assert!((row.climate.surface.value() as f64 * 1e-6 - surface).abs() < 0.00005);
            assert!((row.climate.deep.value() as f64 * 1e-6 - deep).abs() < 0.00005);
            delta.advance(input.year, if input.year == 2025 { 8 } else { 0 }, pathway)?;
            assert_eq!(row.climate, delta);
        }
    }
    Ok(())
}

#[test]
fn one_basin_year_and_opening_atka_observations() -> Result<()> {
    let rows = ecodyco::replay(&basin::baseline())?;
    let first = rows[0];
    assert_eq!(
        first.produced,
        Goods {
            housing: 4000,
            transit: 3000
        }
    );
    assert_eq!((first.metal.used, first.timber.used), (10000, 11000));
    assert_eq!((first.hydro.used, first.gas.used), (12000, 12000));
    assert_eq!(first.weather.climate.sector.value(), 1200);
    assert_eq!(first.weather.climate.milli_ppm, 423003);
    assert_eq!(first.weather.exchange_uw, 630000);
    assert_eq!(first.next.capital, 225000);
    assert_eq!(
        first.next.request,
        Goods {
            housing: 4033,
            transit: 3024
        }
    );
    assert_eq!(rows[1].recycling_request, 2996);
    let observations = basin::observations()?;
    assert_eq!(observations.len(), 75);
    for (i, row) in observations.iter().enumerate() {
        assert_eq!(row["year"], 2025 + i);
    }
    let fixture: Value = serde_json::from_str(include_str!("../spec/basin-opening.json"))?;
    assert_eq!(json!(&observations[..1]), fixture);
    assert_eq!(rows[74].combustion, 231385);
    assert_eq!(rows[74].weather.climate.surface.value(), 2466677);
    Ok(())
}

#[test]
fn limited_output_drives_demand_and_investment() -> Result<()> {
    let no_gas = Policy {
        gas_limit: 0,
        ..Policy::default()
    };
    let state = Basin::new(Pathway::Steady, Economy::Solow)?;
    let (end, year) = state.step(no_gas)?;
    let (_, full) = state.step(Policy::default())?;
    assert_eq!(
        year.produced,
        Goods {
            housing: 2000,
            transit: 1500
        }
    );
    assert_eq!(year.weather.climate.sector.value(), 0);
    assert!(year.next.capital < full.next.capital);
    assert_eq!(year.weather.climate.deep, full.weather.climate.deep);
    assert!(year.weather.climate.surface.value() < full.weather.climate.surface.value());
    let (_, next) = end.step(no_gas)?;
    assert_eq!(next.request, year.next.request);
    assert!(next.request.total() < full.next.request.total() / 2);
    let (_, fixed) = Basin::new(Pathway::Steady, Economy::Constant)?.step(no_gas)?;
    assert_eq!(fixed.produced, year.produced);
    assert_eq!(fixed.next.request, year.request);
    Ok(())
}

#[test]
fn same_investments_until_heat_changes_the_river() -> Result<()> {
    let mut run = basin::baseline();
    let steady = ecodyco::replay(&run)?;
    run.pathway = Pathway::Decline;
    let decline = ecodyco::replay(&run)?;
    let (hot, cool) = steady
        .iter()
        .zip(decline)
        .find(|(a, b)| a.hydro != b.hydro)
        .unwrap();
    assert_eq!(hot.weather.year, 2043);
    assert_eq!((hot.hydro.pressure, cool.hydro.pressure), (2, 1));
    assert!(hot.hydro.generated < cool.hydro.generated);
    assert_eq!((hot.gas.used, cool.gas.used), (2219, 1740));
    Ok(())
}

#[test]
fn invalid_histories_cannot_overwrite_state_or_advance_time() -> Result<()> {
    let mut climate = Climate::default();
    let emission = Emissions {
        year: 2025,
        sector_mtc: 1200,
        outside_mtc: 8300,
    };
    for input in [
        Emissions {
            year: 2026,
            ..emission
        },
        Emissions {
            sector_mtc: u64::MAX,
            ..emission
        },
        Emissions {
            outside_mtc: 1_526_400,
            sector_mtc: 0,
            ..emission
        },
    ] {
        assert!(climate.step(input).is_err());
    }
    assert!(climate.advance(2026, 1, Pathway::Steady).is_err());
    assert_eq!(climate, Climate::default());
    assert!(climate::replay(&[emission, emission]).is_err());
    assert!(climate::replay(&[]).is_err());
    let mut bad = basin::baseline();
    for years in [0, 76, u32::MAX] {
        bad.periods[0].years = years;
        assert!(ecodyco::replay(&bad).is_err());
    }
    let mut invalid = json!({"kind":"ecodyco","experiment":basin::baseline()});
    for (field, value) in [
        ("gasLimit", 25),
        ("hydroPct", 101),
        ("recyclePct", 101),
        ("surface", 1),
    ] {
        let mut req = invalid.clone();
        req["experiment"]["periods"][0]["policy"][field] = json!(value);
        assert!(answer(req.to_string().as_bytes())["error"].is_string());
    }
    invalid["experiment"]["pathway"] = json!("legacy");
    assert!(answer(invalid.to_string().as_bytes())["error"].is_string());
    Ok(())
}

#[test]
fn basin_dst_and_tamper_detection() -> Result<()> {
    for seed in 0..256 {
        basin::exercise(seed).unwrap_or_else(|e| panic!("seed {seed}: {e}"));
    }
    let mut rows = ecodyco::replay(&basin::baseline())?;
    rows[17].metal.end.low += 1;
    assert!(
        basin::check(&rows, Pathway::Steady)
            .unwrap_err()
            .to_string()
            .contains("2042")
    );
    Ok(())
}

#[test]
fn recorded_runs_bind_inputs_model_and_observations() -> Result<()> {
    let trace = basin::record(6)?;
    worldcouncil::dst::verify(&trace)?;
    let mut changed = trace.clone();
    changed["years"][2]["gas"]["used"] = json!(99999);
    assert!(
        worldcouncil::dst::verify(&changed)
            .unwrap_err()
            .to_string()
            .contains("years[2].gas.used")
    );
    for field in ["model", "spec", "experiment", "scheduler"] {
        let mut changed = trace.clone();
        changed[field] = Value::Null;
        assert!(worldcouncil::dst::verify(&changed).is_err());
    }
    Ok(())
}

#[test]
fn published_recovery_and_investment_comparisons() -> Result<()> {
    for (recycle, hydro, early, later, reserve, burned) in [
        (25, 50, 4033, 666, 463536, 231385),
        (75, 50, 3403, 1549, 697814, 307253),
        (25, 90, 4033, 672, 464234, 179202),
        (75, 90, 3449, 2235, 687764, 254001),
    ] {
        let mut experiment = basin::baseline();
        let policy = &mut experiment.periods[0].policy;
        policy.recycle_pct = recycle;
        policy.hydro_pct = hydro;
        let years = ecodyco::replay(&experiment)?;
        assert_eq!(years[1].produced.housing, early);
        let end = years[29];
        assert_eq!(
            (end.produced.housing, end.metal.end.high, end.combustion),
            (later, reserve, burned)
        );
    }
    Ok(())
}
