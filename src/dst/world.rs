//! Independent observers for all World editions. A recorded history contains the
//! ordered council decisions as well as full annual EcoDyco accounts.
use crate::{
    Error, Result,
    climate::Pathway,
    draw,
    ecodyco::Policy,
    world::{self, Campaign, Edition, PROJECTS, Plan, Trade, World, Year, flows, report},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

pub const CASE: &str = "world.annual_v1";

pub const WATER: &str = "world.water_v3";
pub const MANDATE: &str = "world.mandate_v2";

fn sample(seed: u32, edition: Edition) -> Result<(Campaign, Vec<Year>)> {
    let pathway = match seed % 3 {
        0 => Pathway::Decline,
        1 => Pathway::Steady,
        _ => Pathway::Rise,
    };
    let weather_seed = Some(draw(seed, 0x7700, 0));
    let mut state = World::open(pathway, weather_seed, edition)?;
    let mut plans = Vec::new();
    let mut years = Vec::with_capacity(75);
    for k in 0..15 {
        let pick = |stream| draw(seed, 0x7701 + stream, k);
        let mut plan = Plan {
            trade: pick(0) % 4 != 0,
            sufficiency: pick(1) % 2 == 0,
            energy: Policy {
                gas_limit: pick(2) % 25,
                recycle_pct: pick(3) % 101,
                hydro_pct: pick(4) % 101,
            },
            ..Plan::default()
        };
        for (i, region) in state.regions().iter().enumerate() {
            let allowed: Vec<_> = PROJECTS.into_iter().filter(|&p| region.allows(p)).collect();
            // Hold is always eligible.
            plan.projects[i] = allowed[pick(5 + i as u32) as usize % allowed.len()];
        }
        let (end, rows) = state.council(plan)?;
        plans.push(plan);
        years.extend(rows);
        state = end;
    }
    Ok((
        Campaign {
            edition,
            pathway,
            weather_seed,
            plans,
        },
        years,
    ))
}

pub fn check(input: &Campaign, years: &[Year]) -> Result<()> {
    if input.plans.len() != 15 || years.len() != 75 {
        return Err(Error::Balance("world history length"));
    }
    if input.edition != Edition::V1 {
        check_mandates(input, years)?;
    }
    let mut climate = input.edition.climate();
    let mut reported = 0;
    let mut released = 0;
    let mut people = [10_000_000, 12_000_000, 8_000_000];
    let mut grain = [0; 3];
    let mut hydro = [0; 3];
    let mut land = [600000, 500000, 500000];
    let mut restored = [0u64; 3];
    for (n, row) in years.iter().enumerate() {
        let year = 2025 + n as u32;
        let plan = input.plans[n / 5];
        let outside = input.pathway.residual(year, world::OUTSIDE_MTC)?;
        if !plan.trade && row.transfer != Trade::default() {
            return Err(Error::Replay(format!("closed routes {year}")));
        }
        let error = || Error::Replay(format!("world balance in {year}"));
        for (i, r) in row.regions.iter().enumerate() {
            let p = &r.production;
            let (food_in, food_out) = flows(&row.transfer.food, i);
            let (power_in, power_out) = flows(&row.transfer.power, i);
            let crop = r.harvest + r.stored - r.spoiled;
            let home = r.home_need.min(p.served);
            let mut bonus = r.land.habitat / 4000 * 100;
            let vote = if n % 5 == 0 {
                plan.projects[i]
            } else {
                world::Project::Hold
            };
            let reserve = if input.edition == Edition::V3 {
                bonus = bonus.min(100);
                restored[i] += u64::from(vote == world::Project::Restore);
                let requested = restored[i] * 20;
                if vote == world::Project::Expand {
                    restored[i] = restored[i].saturating_sub(1);
                }
                Some(world::Reserve {
                    requested,
                    used: requested.min(r.river_gl.saturating_sub(100)),
                })
            } else {
                None
            };
            let river = ([1200u64, 1100, 1650][i] + bonus)
                .saturating_sub(100 * u64::from(r.drought + climate.pressure()));
            if r.restoration != reserve
                || r.river_gl != river
                || r.ecological_gl != river.min(100)
                || r.people != people[i]
                || r.stored != grain[i]
                || p.hydro.stored != hydro[i]
                || r.land_tc + r.land_store_tc != land[i]
                || r.land.total() != 24000
                || r.pressure() != climate.pressure()
                || r.irrigation_gl + r.ecological_gl + r.reserved_gl() > r.river_gl
                || p.metal.end.total() != 800000
                || p.timber.end.total() != 1200000
                || p.gas.end.total() != 1800000
                || p.gas.used > u64::from(plan.energy.gas_limit) * 1000
                || r.food_gap != r.food_need.saturating_sub(crop + food_in)
                || food_out + r.remaining + r.surplus != crop.saturating_sub(r.food_need)
                || food_in > r.food_need.saturating_sub(crop)
                || home + power_in != r.home_served
                || r.home_served + r.power_gap != r.home_need
                || p.hydro.spilled + r.renewables != p.used_renewable + power_out + r.spill
                || p.hydro.generated + hydro[i] + r.renewables + p.gas.used + power_in
                    != 3 * p.produced.housing
                        + 4 * p.produced.transit
                        + p.metal.recovered
                        + r.home_served
                        + r.farm_power
                        + r.spill
                        + power_out
                        + p.hydro.remaining
                || r.remaining > 2500
                || p.hydro.remaining > 5000
            {
                return Err(error());
            }
            for (j, other) in row.regions.iter().enumerate() {
                let limit = if r.port && other.port { 3000 } else { 1200 };
                if row.transfer.food[i][j] > limit
                    || row.transfer.power[i][j] > 4000
                    || (i == j && (row.transfer.food[i][j] > 0 || row.transfer.power[i][j] > 0))
                {
                    return Err(error());
                }
            }
            people[i] = p.next.workers * 100;
            grain[i] = r.remaining;
            land[i] = r.land_store_tc;
            hydro[i] = p.hydro.remaining;
            released += p.gas.used * 100 + r.land_tc;
        }
        let sector = released / 1_000_000 - reported;
        let expected = climate.step(crate::climate::Emissions {
            year,
            sector_mtc: sector,
            outside_mtc: outside,
        })?;
        if expected != row.weather
            || released != row.cumulative_tc
            || released % 1_000_000 != row.carry_tc
        {
            return Err(error());
        }
        reported += row.weather.climate.sector.value();
        climate = row.weather.climate;
    }
    Ok(())
}

// Reconstruct service dates from the journal, independently of the region timers.
fn check_mandates(input: &Campaign, years: &[Year]) -> Result<()> {
    use world::Project::*;
    for (i, base_wind) in [3000, 2000, 4000].into_iter().enumerate() {
        let mut support = 65u64;
        let mut capacity = 2500u64;
        let mut caretaker = false;
        for (term, period) in years.as_chunks::<5>().0.iter().enumerate() {
            let plan = input.plans[term];
            let work = plan.projects[i];
            let renewal = term >= 5 && input.plans[term - 5].projects[i] == work;
            let cost = match work {
                Hold => 0,
                Restore => 1500,
                Canals | Seeds | Retrofit | Granary | Port if renewal => 500,
                _ => 1000,
            };
            if cost > capacity || (caretaker && work != Hold) {
                return Err(Error::Balance("ineligible regional construction"));
            }
            capacity -= cost;
            let mut severe = 0;
            for (k, y) in period.iter().enumerate() {
                let r = y.regions[i];
                let prior = &input.plans[term.saturating_sub(5)..term + usize::from(k != 0)];
                let wind = prior.iter().filter(|p| p.projects[i] == Wind).count() as u64;
                let port = prior.iter().any(|p| p.projects[i] == Port);
                let made = r.production.produced.total();
                let credit = if support < 40 {
                    (made / 20).min(120)
                } else {
                    made / 10
                };
                let loss = u64::from(plan.trade)
                    + 2 * u64::from(plan.sufficiency)
                    + (20 * r.food_gap).div_ceil(r.food_need)
                    + (15 * r.power_gap).div_ceil(r.home_need)
                    + u64::from(r.habitat_score < 35);
                support = (support + 2).saturating_sub(loss).min(100);
                capacity = (capacity + credit).min(if support < 40 { 1000 } else { 3000 });
                severe += usize::from(10 * r.food_gap >= r.food_need);
                if k == 4 {
                    if caretaker {
                        capacity = capacity.max(1000);
                    }
                    caretaker = !caretaker && severe >= 3;
                    if caretaker {
                        capacity = 0;
                    }
                }
                if r.capacity != capacity
                    || r.support != support
                    || r.land.wind != base_wind + wind * 1000
                    || r.port != port
                {
                    return Err(Error::Replay(format!(
                        "regional mandate {i} in {}",
                        y.weather.year
                    )));
                }
            }
        }
    }
    Ok(())
}

pub fn exercise(seed: u32) -> Result<()> {
    for edition in [Edition::V1, Edition::V2, Edition::V3] {
        let (campaign, live) = sample(seed, edition)?;
        check(&campaign, &live)?;
        let (_, replayed) = world::replay(&campaign)?;
        if live != replayed {
            return super::compare(&json!(live), &json!(replayed), "years");
        }
    }
    Ok(())
}

pub fn record(seed: u32) -> Result<Value> {
    record_edition(seed, Edition::V1)
}

pub fn record_edition(seed: u32, edition: Edition) -> Result<Value> {
    let (campaign, years) = sample(seed, edition)?;
    let model = Sha256::digest(crate::v1_text(concat!(
        include_str!("../world/mod.rs"),
        include_str!("../world/region.rs"),
        include_str!("../ecodyco/mod.rs"),
        include_str!("../ecodyco/stock.rs"),
        include_str!("../ecodyco/economy.rs"),
        include_str!("../climate.rs")
    )));
    let (case, spec) = match edition {
        Edition::V1 => (
            CASE,
            Sha256::digest(include_bytes!("../../spec/world.json")),
        ),
        Edition::V3 => (
            WATER,
            Sha256::digest(include_bytes!("../../spec/water.json")),
        ),
        Edition::V2 => (
            MANDATE,
            Sha256::digest(include_bytes!("../../spec/mandate.json")),
        ),
    };
    Ok(
        json!({"case":case,"version":1,"seed":seed,"generator":"splitmix64-v1","scheduler":1,
        "model":hex::encode(model),"spec":hex::encode(spec),"campaign":campaign,"years":years}),
    )
}

pub fn observations() -> Result<Vec<Value>> {
    let campaign = report::strategy(Pathway::Rise, 1);
    let (_, years) = world::replay(&campaign)?;
    let mut rows = Vec::new();
    let mut carbon = world::OPENING_CARBON;
    let mut reported = 0;
    let mut released = 0;
    let mut opening = 0;
    for y in years {
        let c = y.weather.climate;
        let sum = |f: fn(&world::Account) -> u64| y.regions.iter().map(f).sum::<u64>();
        carbon += c.outside.value() + c.sector.value();
        reported += c.sector.value() * 1_000_000;
        released += sum(|a| a.production.gas.used * 100 + a.land_tc);
        let heat = y.regions.map(|a| a.pressure());
        let food_sources = sum(|a| a.harvest + a.stored);
        let food_uses = sum(|a| a.spoiled + a.remaining + a.surplus + a.food_need - a.food_gap);
        let power_sources = sum(|a| {
            a.renewables
                + a.production.hydro.stored
                + a.production.hydro.generated
                + a.production.gas.used
        });
        let power_uses = sum(|a| {
            a.production.hydro.remaining
                + a.spill
                + a.home_served
                + a.farm_power
                + a.production.produced.ingredients().power
                + a.production.recycling_power
        });
        rows.push(json!({
            "year":y.weather.year,"regions":y.regions.len(),"land":sum(|r|r.land.total()),
            "metal":sum(|r|r.production.metal.end.total()),"gas":sum(|r|r.production.gas.end.total()),
            "timber":sum(|r|r.production.timber.end.total()),
            "waterUsed":sum(|r|r.irrigation_gl+r.ecological_gl),"waterAvailable":sum(|r|r.river_gl),
            "foodSources":food_sources,"foodUses":food_uses,"powerSources":power_sources,"powerUses":power_uses,
            "sent":y.transfer.food.iter().flatten().sum::<u64>(),
            "received":sum(|a|a.food_need.saturating_sub(a.harvest+a.stored-a.spoiled)-a.food_gap),
            "energySent":y.transfer.power.iter().flatten().sum::<u64>(),
            "energyReceived":sum(|a|a.home_served-a.home_need.min(a.production.served)),
            "carbonIn":carbon,"carbonOut":c.accounted_mtc(),"released":released,"atmosphere":reported+y.carry_tc,
            "heatMin":heat.iter().min(),"heatMax":heat.iter().max(),"opening":opening,"population":y.population(),
            "foodGap":y.food_gap(),"powerGap":y.power_gap(),"biodiversity":sum(|r|r.habitat_score)
        }));
        opening = c.pressure();
    }
    Ok(rows)
}
