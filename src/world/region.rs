//! Regional annual production. Water is in GL, area in km², food in kt,
//! power in GWh, and carbon in tonnes of carbon. Workers are in hundreds.
use super::{Edition, Plan, Project};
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
    mandate: Option<Mandate>,
    restored_zones: Option<u64>,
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

// Timers count five-year terms. Baseline wind is outside the council's fleet.
const FIXED: [Project; 5] = [
    Project::Canals,
    Project::Seeds,
    Project::Retrofit,
    Project::Granary,
    Project::Port,
];
const LIFETIME: u8 = 6;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Mandate {
    works: [u8; 5],
    wind: [u8; 7],
    severe: u8,
    caretaker: bool,
}

impl Mandate {
    fn commission(&mut self, project: Project) -> Result<()> {
        if let Some(i) = FIXED.iter().position(|&p| p == project) {
            self.works[i] = LIFETIME;
        }
        if project == Project::Wind {
            *self
                .wind
                .iter_mut()
                .find(|t| **t == 0)
                .ok_or(Error::Balance("wind sites"))? = LIFETIME;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Reserve {
    pub requested: u64,
    pub used: u64,
}

pub const WATER_PER_ZONE: u64 = 20;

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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub restoration: Option<Reserve>,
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
    pub fn reserved_gl(&self) -> u64 {
        self.restoration.map_or(0, |w| w.used)
    }
    pub fn emitted_tc(&self) -> u64 {
        self.production.gas.used * 100 + self.land_tc
    }
    pub fn pressure(&self) -> u32 {
        self.production.hydro.pressure
    }
}

impl Region {
    pub fn caretaker(&self) -> bool {
        self.mandate.is_some_and(|m| m.caretaker)
    }
    pub fn expiries(&self, year: u32) -> Vec<(Project, u32)> {
        let Some(m) = self.mandate else { return vec![] };
        let mut dates: Vec<_> = FIXED
            .into_iter()
            .zip(m.works)
            .chain(m.wind.into_iter().map(|t| (Project::Wind, t)))
            .filter(|(_, t)| *t > 0)
            .map(|(p, t)| (p, year + u32::from(t) * 5))
            .collect();
        dates.sort_by_key(|(_, date)| *date);
        dates
    }
    pub(crate) fn cost(&self, project: Project) -> u64 {
        if let Some(m) = self.mandate
            && let Some(i) = FIXED.iter().position(|&p| p == project)
            && m.works[i] == 1
        {
            return 500;
        }
        match project {
            Project::Hold => 0,
            Project::Restore if self.mandate.is_some() => 1500,
            _ => 1000,
        }
    }
    pub(crate) fn capacity(self) -> u64 {
        self.capacity
    }

    pub(super) fn inherited_land(self) -> Land {
        self.land
    }
    pub(super) fn service_years() -> u32 {
        u32::from(LIFETIME) * 5
    }
    pub(super) fn area(self) -> u64 {
        self.land.total()
    }
    pub(super) fn carbon_store(self) -> u64 {
        self.land_carbon
    }
    pub(super) fn opening(edition: Edition) -> [Self; 3] {
        // Delta, foundry basin, uplands. Each zone covers 1,000 km².
        [
            (100000, 1200, 65, 11, 6, 3),
            (120000, 1100, 110, 10, 5, 2),
            (80000, 1650, 135, 14, 5, 4),
        ]
        .map(|(workers, river_gl, hydro_scale, f, h, w)| Self {
            mandate: (edition != Edition::V1).then(Mandate::default),
            restored_zones: (edition == Edition::V3).then_some(0),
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
        self.blocker(project).is_none()
    }

    /// The first binding constraint in the same order used for admission.
    pub(crate) fn blocker(&self, project: Project) -> Option<&'static str> {
        if project == Project::Hold {
            return None;
        }
        if self.caretaker() {
            return Some("caretaker");
        }
        if self.capacity < self.cost(project) {
            return Some("capacity");
        }
        if let Some(m) = self.mandate
            && let Some(i) = FIXED.iter().position(|&p| p == project)
        {
            return (m.works[i] > 1).then_some("renewal not yet due");
        }
        let unavailable = match project {
            Project::Canals => self.canals,
            Project::Retrofit => self.retrofit,
            Project::Seeds => self.seeds,
            Project::Granary => self.granary,
            Project::Port => self.port,
            Project::Wind => return (self.land.open < 1000).then_some("open land"),
            Project::Restore => return (self.land.farms < 1000).then_some("farmland"),
            Project::Expand => {
                return (self.land.habitat < 1000 || self.land_carbon < 100_000)
                    .then_some("habitat");
            }
            Project::Hold => false,
        };
        unavailable.then_some("already built")
    }

    // Eligibility uses opening capacity. Commission after the first harvest.
    fn build(&mut self, project: Project) -> Result<u64> {
        if !self.allows(project) {
            return Err(Error::Invalid(
                "Project needs capacity, land or an unused upgrade",
            ));
        }
        self.capacity -= self.cost(project);
        if let Some(m) = &mut self.mandate {
            m.commission(project)?;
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
                // Clearing retires restored habitat first, after this harvest.
                if let Some(zones) = &mut self.restored_zones {
                    *zones = zones.saturating_sub(1);
                }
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
        let mut bonus = land.habitat / 4000 * 100;
        if self.restored_zones.is_some() {
            bonus = bonus.min(100);
        }
        let river_gl = (self.river_gl + bonus).saturating_sub(100 * (u64::from(drought) + heat));
        let ecological_gl = river_gl.min(100);
        // Water is committed at the vote, even though land changes after harvest.
        let restoration = self.restored_zones.as_mut().map(|zones| {
            *zones += u64::from(project == Project::Restore);
            let requested = *zones * WATER_PER_ZONE;
            Reserve {
                requested,
                used: requested.min(river_gl - ecological_gl),
            }
        });
        let available = river_gl - ecological_gl - restoration.map_or(0, |w| w.used);
        let water_cost = if self.canals { 60 } else { 100 };
        let energy_cost = if self.canals { 750 } else { 1000 };
        let area = land.farms.min(available * 1000 / water_cost);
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
        let mut credit = production.produced.total() / if self.support < 40 { 20 } else { 10 };
        if self.mandate.is_some() && self.support < 40 {
            credit = credit.min(120);
        }
        self.capacity = (self.capacity + credit).min(3000);
        Ok(Account {
            people,
            drought,
            land,
            habitat_score,
            river_gl,
            irrigation_gl,
            ecological_gl,
            restoration,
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

    pub(super) fn finish(&mut self, row: &mut Account, handover: bool, plan: Plan) {
        // A newly commissioned store can take its first harvest at the close.
        // A retiring store releases its last batch once, even without replacement.
        self.grain = 0;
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
        let policy = if self.mandate.is_some() {
            plan.support_cost()
        } else {
            0
        };
        self.support = (self.support + 2).saturating_sub(loss + policy).min(100);
        if let Some(m) = &mut self.mandate {
            if self.support < 40 {
                self.capacity = self.capacity.min(1000);
            }
            m.severe += u8::from(row.food_gap * 10 >= row.food_need);
            if handover {
                if m.caretaker {
                    // A recovery term cannot lock the player out permanently.
                    self.capacity = self.capacity.max(1000);
                    m.caretaker = false;
                } else if m.severe >= 3 {
                    m.caretaker = true;
                    self.capacity = 0;
                }
                m.severe = 0;
                for t in &mut m.works {
                    *t = t.saturating_sub(1);
                }
                [
                    self.canals,
                    self.seeds,
                    self.retrofit,
                    self.granary,
                    self.port,
                ] = m.works.map(|t| t > 0);
                for t in &mut m.wind {
                    if *t == 1 {
                        self.land.wind -= 1000;
                        self.land.open += 1000;
                    }
                    *t = t.saturating_sub(1);
                }
            }
        }
        row.capacity = self.capacity;
        row.support = self.support;
    }
}
