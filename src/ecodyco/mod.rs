//! worldcouncil basin v1. A pure annual transition over EcoDyco stock,
//! flow and recipe sheets coupled to the same climate used by the delta.
//! All quantities except years, policy settings and climate use milli-units.
//! Only commands can be deserialized. Internal stocks come from replay.
mod economy;
mod stock;

use crate::{
    Error, Result,
    climate::{Climate, Emissions, Observation, Pathway},
};
pub use economy::{Constraint, EconomyState, Goods, Inputs};
use serde::{Deserialize, Serialize};
use stock::Resource;
pub use stock::{Sheet, Stock};

const Q: u64 = 1000;
const STORAGE: u64 = 5 * Q;
const METAL: Resource = Resource {
    opening: Stock {
        high: 770 * Q,
        ready: 3 * Q,
        low: 27 * Q,
        intensity: 11 * Q,
        capital: 50 * Q,
    },
    friction: 12_000,
    renewal_pct: 0,
};
const TIMBER: Resource = Resource {
    opening: Stock {
        high: 1120 * Q,
        ready: 3 * Q,
        low: 77 * Q,
        intensity: 12 * Q,
        capital: 55 * Q,
    },
    friction: 12_000,
    renewal_pct: 18,
};
const GAS: Resource = Resource {
    opening: Stock {
        high: 1720 * Q,
        ready: 4 * Q,
        low: 76 * Q,
        intensity: 14 * Q,
        capital: 60 * Q,
    },
    friction: 8000,
    renewal_pct: 0,
};

fn depreciate(capital: u64) -> u64 {
    capital - capital / 25
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Economy {
    Constant,
    Solow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Policy {
    pub gas_limit: u32,
    pub recycle_pct: u32,
    pub hydro_pct: u32,
}
impl Default for Policy {
    fn default() -> Self {
        Self {
            gas_limit: 16,
            recycle_pct: 25,
            hydro_pct: 50,
        }
    }
}
impl Policy {
    fn validate(self) -> Result<()> {
        if self.gas_limit > 24 || self.recycle_pct > 100 || self.hydro_pct > 100 {
            return Err(Error::Invalid("Gas limit must be 0–24 and shares 0–100"));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Period {
    pub years: u32,
    pub policy: Policy,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Experiment {
    pub pathway: Pathway,
    pub economy: Economy,
    pub periods: Vec<Period>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hydro {
    pub pressure: u32,
    pub incident: u64,
    pub stored: u64,
    pub generated: u64,
    pub used: u64,
    pub spilled: u64,
    pub remaining: u64,
    pub capital: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Year {
    pub policy: Policy,
    pub request: Goods,
    pub produced: Goods,
    pub binding: Constraint,
    pub recycling_request: u64,
    pub recycling_power: u64,
    pub metal: Sheet,
    pub timber: Sheet,
    pub gas: Sheet,
    pub hydro: Hydro,
    pub next: EconomyState,
    pub combustion: u64,
    pub carbon_remainder: u64,
    pub weather: Observation,
}

/// Physical economy without its own clock or atmosphere. The stand-alone
/// basin and every region of the world use exactly the same dispatch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Industry {
    economy: EconomyState,
    metal: Stock,
    timber: Stock,
    gas: Stock,
    metal_waste: u64,
    stored: u64,
    hydro_capital: u64,
}

pub(crate) struct Grid {
    pub pressure: u32,
    pub incident: u64,
    pub renewable: u64,
    pub priority: u64,
    pub workers: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub(crate) struct Production {
    pub request: Goods,
    pub produced: Goods,
    pub binding: Constraint,
    pub recycling_request: u64,
    pub recycling_power: u64,
    pub metal: Sheet,
    pub timber: Sheet,
    pub gas: Sheet,
    pub hydro: Hydro,
    pub next: EconomyState,
    pub served: u64,
    pub used_renewable: u64,
}

impl Industry {
    pub(crate) fn new(workers: u64) -> Self {
        let hydro_capital = 60 * Q;
        let capital =
            hydro_capital + METAL.opening.capital + TIMBER.opening.capital + GAS.opening.capital;
        Self {
            economy: EconomyState {
                capital,
                workers,
                productivity: Q,
                request: economy::INITIAL,
            },
            metal: METAL.opening,
            timber: TIMBER.opening,
            gas: GAS.opening,
            metal_waste: 0,
            stored: 0,
            hydro_capital,
        }
    }

    pub(crate) fn workers(&self) -> u64 {
        self.economy.workers
    }

    pub(crate) fn produce(
        self,
        policy: Policy,
        law: Economy,
        grid: Grid,
    ) -> Result<(Self, Production)> {
        policy.validate()?;
        let request = self.economy.request;
        // A 75-year run can use at most 120 hydro + 5 stored + 24 gas
        // per year. Bound the request too, before scaling recipe products.
        if request.total() > 2000 * Q {
            return Err(Error::Balance("basin request range"));
        }
        let need = request.ingredients();
        let recycling_request =
            (self.metal_waste * u64::from(policy.recycle_pct) / 100).min(self.metal.low);
        let mut metal = METAL.extract(self.metal, need.metal)?;
        let mut timber = TIMBER.extract(self.timber, need.timber)?;

        // Flow sheet. Installed fraction K/600, efficiency 60%. Heat
        // from the previous close affects this year's incoming river flow.
        let Grid {
            pressure,
            incident,
            renewable,
            priority,
            workers,
        } = grid;
        let generated = incident * 60 * self.hydro_capital.min(600 * Q) / (100 * 600 * Q);
        let water_power = self.stored + generated;
        let clean = renewable + water_power;
        let cap = u64::from(policy.gas_limit) * Q;
        let gas_request = (priority + need.power + recycling_request)
            .saturating_sub(clean)
            .min(cap);
        let mut gas = GAS.extract(self.gas, gas_request)?;

        let available = Inputs {
            metal: metal.end.ready,
            timber: timber.end.ready,
            power: (clean + gas.end.ready.min(cap)).saturating_sub(priority),
        };
        let (produced, recovered, binding) = request.allocate(available, recycling_request);
        let used = produced.ingredients();
        let recycling_power = recovered;
        let served = priority.min(clean + gas.end.ready.min(cap));
        let power = served + used.power + recycling_power;
        let used_renewable = power.min(renewable);
        let used_hydro = (power - used_renewable).min(water_power);
        let burned = power - used_hydro - used_renewable;
        let remaining = (water_power - used_hydro).min(STORAGE);
        let spilled = water_power - used_hydro - remaining;
        if burned > cap
            || used_hydro + remaining + spilled != water_power
            || produced.total() > request.total()
        {
            return Err(Error::Balance("basin recipes or power"));
        }
        // Save 20% of realized inputs. The player directs the energy
        // investment between the two technologies. Neither receives a subsidy.
        let investment = (power - used_renewable) / 5;
        let hydro_share = investment * u64::from(policy.hydro_pct) / 100;
        metal.settle(self.metal, used.metal, recovered, used.metal / 5)?;
        timber.settle(self.timber, used.timber, 0, used.timber / 5)?;
        gas.settle(self.gas, burned, 0, investment - hydro_share)?;
        let hydro = Hydro {
            pressure,
            incident,
            stored: self.stored,
            generated,
            used: used_hydro,
            spilled,
            remaining,
            capital: depreciate(self.hydro_capital) + hydro_share,
        };
        let capital = metal.end.capital + timber.end.capital + gas.end.capital + hydro.capital;
        let next = self.economy.next(law, produced, capital, workers)?;

        let end = Self {
            economy: next,
            metal: metal.end,
            timber: timber.end,
            gas: gas.end,
            metal_waste: metal.loss + metal.used,
            stored: remaining,
            hydro_capital: hydro.capital,
        };
        Ok((
            end,
            Production {
                request,
                produced,
                binding,
                recycling_request,
                recycling_power,
                metal,
                timber,
                gas,
                hydro,
                next,
                served,
                used_renewable,
            },
        ))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Basin {
    year: u32,
    pathway: Pathway,
    law: Economy,
    industry: Industry,
    combustion: u64,
    climate: Climate,
}

impl Basin {
    pub fn new(pathway: Pathway, law: Economy) -> Result<Self> {
        pathway.outside(2025)?;
        Ok(Self {
            year: 2025,
            pathway,
            law,
            industry: Industry::new(100 * Q),
            combustion: 0,
            climate: Climate::default(),
        })
    }

    pub fn step(self, policy: Policy) -> Result<(Self, Year)> {
        let outside_mtc = self.pathway.outside(self.year)?;
        let pressure = self.climate.pressure();
        let grid = Grid {
            pressure,
            incident: 200 * Q * (100 - 4 * u64::from(pressure.min(20))) / 100,
            renewable: 0,
            priority: 0,
            workers: None,
        };
        let (
            industry,
            Production {
                request,
                produced,
                binding,
                recycling_request,
                recycling_power,
                metal,
                timber,
                gas,
                hydro,
                next,
                ..
            },
        ) = self.industry.produce(policy, self.law, grid)?;
        let burned = gas.used;
        // One gas unit represents 100 MtC. Carry tenths of MtC across
        // ticks so rounding cannot erase repeated small burns.
        let combustion = self.combustion + burned;
        let sector_mtc = combustion / 10 - self.combustion / 10;
        let weather = self.climate.step(Emissions {
            year: self.year,
            sector_mtc,
            outside_mtc,
        })?;
        let row = Year {
            policy,
            request,
            produced,
            binding,
            recycling_request,
            recycling_power,
            metal,
            timber,
            gas,
            hydro,
            next,
            combustion,
            carbon_remainder: combustion % 10,
            weather,
        };
        let end = Self {
            year: self.year + 1,
            industry,
            combustion,
            climate: weather.climate,
            ..self
        };
        Ok((end, row))
    }
}

pub fn replay(experiment: &Experiment) -> Result<Vec<Year>> {
    let mut basin = Basin::new(experiment.pathway, experiment.economy)?;
    if experiment.periods.is_empty() || experiment.periods.len() > 75 {
        return Err(Error::Invalid("Supply 1–75 periods"));
    }
    let mut rows = Vec::new();
    for period in &experiment.periods {
        if period.years == 0 || period.years > 2100 - basin.year {
            return Err(Error::Invalid("Periods must cover 1–75 years in total"));
        }
        for _ in 0..period.years {
            let (next, row) = basin.step(period.policy)?;
            rows.push(row);
            basin = next;
        }
    }
    Ok(rows)
}
