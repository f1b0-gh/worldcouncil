//! Regional annual production. Water is in GL, area in km², food in kt,
//! power in GWh, and carbon in tonnes of carbon. Workers are in hundreds.
use super::{Plan, Project};
use crate::{
    Error, Result,
    ecodyco::{Economy, Grid, Industry, Production},
};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Land {
    pub farms: u64,
    pub habitat: u64,
    pub wind: u64,
    pub open: u64,
    pub restoring: u64,
}
impl Land {
    pub fn total(self) -> u64 {
        self.farms + self.habitat + self.wind + self.open + self.restoring
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Region {
    industry: Industry,
    ceiling: u64,
    river_gl: u64,
    hydro_scale: u64,
    land: Land,
    canals: bool,
    retrofit: bool,
    seeds: bool,
    granary: bool,
    port: bool,
    grain: u64,
    condition: u64,
    support: u64,
    capacity: u64,
    hardship: bool,
    land_carbon: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub people: u64,
    pub drought: u32,
    pub land: Land,
    pub habitat_score: u64,
    pub river_gl: u64,
    pub irrigation_gl: u64,
    pub ecological_gl: u64,
    pub home_need: u64,
    pub home_served: u64,
    pub farm_power: u64,
    pub renewables: u64,
    pub harvest: u64,
    pub port: bool,
    pub stored: u64,
    pub spoiled: u64,
    pub remaining: u64,
    pub food_need: u64,
    pub food_gap: u64,
    pub power_gap: u64,
    pub surplus: u64,
    pub spill: u64,
    pub land_tc: u64,
    pub land_store_tc: u64,
    pub support: u64,
    pub capacity: u64,
    pub(crate) production: Production,
}

impl Account {
    pub fn emitted_tc(&self) -> u64 {
        self.production.gas.used * 100 + self.land_tc
    }
    pub fn pressure(&self) -> u32 {
        self.production.hydro.pressure
    }
}

impl Region {
    pub(super) fn capacity(self) -> u64 {
        self.capacity
    }

    pub(super) fn area(self) -> u64 {
        self.land.total()
    }
    pub(super) fn carbon_store(self) -> u64 {
        self.land_carbon
    }
    pub(super) fn opening() -> [Self; 3] {
        // Delta, foundry basin, uplands. Each zone covers 1,000 km².
        [
            (100000, 1200, 65, 11, 6, 3),
            (120000, 1100, 110, 10, 5, 2),
            (80000, 1650, 135, 14, 5, 4),
        ]
        .map(|(workers, river_gl, hydro_scale, f, h, w)| Self {
            industry: Industry::new(workers),
            ceiling: workers * 3 / 2,
            river_gl,
            hydro_scale,
            land: Land {
                farms: f * 1000,
                habitat: h * 1000,
                wind: w * 1000,
                open: (24 - f - h - w) * 1000,
                restoring: 0,
            },
            canals: false,
            retrofit: false,
            seeds: false,
            granary: false,
            port: false,
            grain: 0,
            condition: 85,
            support: 65,
            capacity: 2500,
            hardship: false,
            land_carbon: h * 100_000,
        })
    }

    pub fn allows(&self, project: Project) -> bool {
        if project == Project::Hold {
            return true;
        }
        if self.capacity < 1000 {
            return false;
        }
        match project {
            Project::Hold => true,
            Project::Canals => !self.canals,
            Project::Retrofit => !self.retrofit,
            Project::Seeds => !self.seeds,
            Project::Granary => !self.granary,
            Project::Port => !self.port,
            Project::Wind => self.land.open >= 1000,
            Project::Restore => self.land.farms >= 1000,
            Project::Expand => self.land.habitat >= 1000 && self.land_carbon >= 100_000,
        }
    }

    // Eligibility uses opening capacity. Commission after the first harvest.
    fn build(&mut self, project: Project) -> Result<u64> {
        if !self.allows(project) {
            return Err(Error::Invalid(
                "Project needs capacity, land or an unused upgrade",
            ));
        }
        if project != Project::Hold {
            self.capacity -= 1000;
        }
        let l = &mut self.land;
        match project {
            Project::Hold => {}
            Project::Canals => self.canals = true,
            Project::Retrofit => self.retrofit = true,
            Project::Seeds => self.seeds = true,
            Project::Granary => self.granary = true,
            Project::Port => self.port = true,
            Project::Wind => {
                l.open -= 1000;
                l.wind += 1000;
            }
            Project::Restore => {
                l.farms -= 1000;
                l.restoring += 1000;
            }
            Project::Expand => {
                l.habitat -= 1000;
                l.farms += 1000;
                self.land_carbon -= 100_000;
                return Ok(100_000);
            }
        }
        Ok(0)
    }

    pub(super) fn produce(
        &mut self,
        plan: Plan,
        project: Project,
        drought: u32,
        pressure: u32,
    ) -> Result<Account> {
        let land = self.land;
        let workers = self.industry.workers();
        let people = workers * 100;
        // A shortage slows settlement growth. No lost population or annual
        // shortfall is written off to meet the next council's target.
        let growth = workers * (self.ceiling - workers)
            / (self.ceiling * if self.hardship { 100 } else { 50 });
        let heat = u64::from(pressure);
        let river_gl = (self.river_gl + land.habitat / 4000 * 100)
            .saturating_sub(100 * (u64::from(drought) + heat));
        let ecological_gl = river_gl.min(100);
        let water_cost = if self.canals { 60 } else { 100 };
        let energy_cost = if self.canals { 750 } else { 1000 };
        let area = land
            .farms
            .min((river_gl - ecological_gl) * 1000 / water_cost);
        let requested_power = (area * energy_cost).div_ceil(1000);
        let home_need = (people
            * (800 + heat * 100)
            * if self.retrofit { 75 } else { 100 }
            * if plan.sufficiency { 85 } else { 100 })
        .div_ceil(10_000_000_000);
        let food_need = (people * if plan.sufficiency { 270 } else { 300 }).div_ceil(1_000_000);
        // Run-of-river generation precedes downstream withdrawal.
        let incident = 200_000 * self.hydro_scale * river_gl / (100 * (self.river_gl + 100));
        let renewables = 4000 + land.wind * 4;
        let (next, production) = self.industry.produce(
            plan.energy,
            Economy::Solow,
            Grid {
                pressure,
                incident,
                renewable: renewables,
                priority: home_need + requested_power,
                workers: Some(workers + growth),
            },
        )?;
        let home_served = production.served.min(home_need);
        let farm_power = production.served - home_served;
        let planted = area.min(farm_power * 1000 / energy_cost);
        let irrigation_gl = (planted * water_cost).div_ceil(1000);
        let habitat_score = self.condition * land.habitat.min(8000) / 8000;
        let fish = land.habitat.saturating_sub(4000) * self.condition / 1000;
        let harvest = planted * if self.seeds { 390 } else { 300 } / 1000 + fish;
        let spill = renewables - production.used_renewable + production.hydro.spilled;
        let stored = self.grain;
        let port = self.port;
        let spoiled = stored.div_ceil(20);
        let food = harvest + stored - spoiled;
        let land_tc = self.build(project)?;
        self.industry = next;
        // Extractive pressure, low flows and small disconnected habitats
        // reduce ecological condition. Recovery takes several annual ticks.
        let target = (55 + land.habitat.min(8000) / 160)
            .saturating_sub(
                heat * 3 + production.timber.gross / 2500 + u64::from(ecological_gl < 100) * 15,
            )
            .min(100);
        self.condition = if target > self.condition {
            target.min(self.condition + 2)
        } else {
            target.max(self.condition.saturating_sub(4))
        };
        self.capacity = (self.capacity
            + production.produced.total() / if self.support < 40 { 20 } else { 10 })
        .min(3000);
        Ok(Account {
            people,
            drought,
            land,
            habitat_score,
            river_gl,
            irrigation_gl,
            ecological_gl,
            home_need,
            home_served,
            farm_power,
            renewables,
            harvest,
            port,
            stored,
            spoiled,
            remaining: 0,
            food_need,
            food_gap: food_need.saturating_sub(food),
            power_gap: home_need - home_served,
            surplus: food.saturating_sub(food_need),
            spill,
            land_tc,
            land_store_tc: self.land_carbon,
            support: self.support,
            capacity: self.capacity,
            production,
        })
    }

    pub(super) fn finish(&mut self, row: &mut Account, handover: bool) {
        // A newly commissioned store can take its first harvest at the close.
        if self.granary {
            self.grain = row.surplus.min(2500);
            row.remaining = self.grain;
            row.surplus -= self.grain;
        }
        if handover {
            self.land.habitat += self.land.restoring;
            self.land.restoring = 0;
        }
        self.hardship = row.food_gap > 0 || row.power_gap > 0;
        let loss = (row.food_gap * 20).div_ceil(row.food_need)
            + (row.power_gap * 15).div_ceil(row.home_need)
            + u64::from(row.habitat_score < 35);
        self.support = (self.support + 2).saturating_sub(loss).min(100);
        row.support = self.support;
    }
}
