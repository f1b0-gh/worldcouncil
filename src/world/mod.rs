//! One immutable opening atmosphere, three concurrent regional
//! accounts, a clearing step, then one climate advance. No I/O or host RNG.
mod region;
pub mod report;
pub mod view;
use crate::{
    Error, Result,
    climate::{Climate, Emissions, Observation, Pathway, Scenario},
    ecodyco::Policy,
};
pub use region::{Account, Land, Region, Reserve, WATER_PER_ZONE};
use serde::{Deserialize, Serialize};

pub const NAMES: [&str; 3] = ["River Delta", "Foundry Basin", "Highlands"];
pub const PROJECTS: [Project; 9] = [
    Project::Hold,
    Project::Canals,
    Project::Retrofit,
    Project::Seeds,
    Project::Wind,
    Project::Granary,
    Project::Port,
    Project::Restore,
    Project::Expand,
];
// Fixed reference inventory. It must not be re-estimated when policy changes.
pub const OUTSIDE_MTC: u64 = 11_496;
pub const OPENING_CARBON: u64 = 304305;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Project {
    #[default]
    Hold,
    Canals,
    Retrofit,
    Seeds,
    Wind,
    Granary,
    Port,
    Restore,
    Expand,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Edition {
    // Historical downloads do not have an edition field.
    #[default]
    V1,
    V2,
    V3,
}
impl Edition {
    fn original(&self) -> bool {
        *self == Self::V1
    }
    pub(crate) fn climate(self) -> Climate {
        let mut climate = Climate::world();
        if !self.original() {
            climate.surface = crate::climate::MicroKelvin::world_2025();
        }
        climate
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Plan {
    pub energy: Policy,
    pub projects: [Project; 3],
    pub trade: bool,
    pub sufficiency: bool,
}
impl Default for Plan {
    fn default() -> Self {
        Self {
            energy: Policy::default(),
            projects: [Project::Hold; 3],
            trade: false,
            sufficiency: false,
        }
    }
}
impl Plan {
    pub fn support_cost(self) -> u64 {
        u64::from(self.trade) + 2 * u64::from(self.sufficiency)
    }
    pub fn continuing(self) -> Self {
        Self {
            projects: [Project::Hold; 3],
            ..self
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Campaign {
    #[serde(default, skip_serializing_if = "Edition::original")]
    pub edition: Edition,
    pub pathway: Pathway,
    pub weather_seed: Option<u32>,
    pub plans: Vec<Plan>,
}
impl Default for Campaign {
    fn default() -> Self {
        Self {
            edition: Edition::V1,
            pathway: Pathway::Steady,
            weather_seed: None,
            plans: Vec::new(),
        }
    }
}

impl Campaign {
    pub fn current() -> Self {
        Self {
            edition: Edition::V2,
            ..Self::default()
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Default)]
pub struct Trade {
    // Sender first. Only excess can leave. No transshipment in the same year.
    pub food: [[u64; 3]; 3],
    pub power: [[u64; 3]; 3],
}

impl Trade {
    fn settle(rows: &mut [Account; 3], year: u32) -> Self {
        let mut trade = Self::default();
        for i in 0..3 {
            let from = (year as usize + i) % 3;
            for step in 1..3 {
                let to = (from + step) % 3;
                let limit = if rows[from].port && rows[to].port {
                    3000
                } else {
                    1200
                };
                let food = rows[from].surplus.min(rows[to].food_gap).min(limit);
                let power = rows[from].spill.min(rows[to].power_gap).min(4000);
                rows[from].surplus -= food;
                rows[to].food_gap -= food;
                rows[from].spill -= power;
                rows[to].power_gap -= power;
                rows[to].home_served += power;
                trade.food[from][to] = food;
                trade.power[from][to] = power;
            }
        }
        trade
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Year {
    pub regions: [Account; 3],
    pub transfer: Trade,
    pub weather: Observation,
    pub cumulative_tc: u64,
    pub carry_tc: u64,
}

impl Year {
    pub fn food_gap(&self) -> u64 {
        self.regions.iter().map(|r| r.food_gap).sum()
    }
    pub fn power_gap(&self) -> u64 {
        self.regions.iter().map(|r| r.power_gap).sum()
    }
    pub fn emissions(&self) -> u64 {
        self.regions.iter().map(Account::emitted_tc).sum()
    }
    pub fn population(&self) -> u64 {
        self.regions.iter().map(|r| r.people).sum()
    }

    fn audit(&self, before: &World, after: &World, plan: Plan) -> Result<()> {
        let climate = self.weather.climate;
        if climate.accounted_mtc() != OPENING_CARBON + climate.cumulative_mtc()
            || self.cumulative_tc != before.cumulative_tc + self.emissions()
            || before.carry() + self.emissions()
                != climate.sector.value() * 1_000_000 + self.carry_tc
        {
            return Err(Error::Balance("shared carbon ledger"));
        }
        for (i, r) in self.regions.iter().enumerate() {
            let p = &r.production;
            let h = p.hydro;
            let (food_in, food_out) = flows(&self.transfer.food, i);
            let (power_in, power_out) = flows(&self.transfer.power, i);
            if r.land.total() != 24000
                || after.regions[i].area() != 24000
                || r.irrigation_gl + r.ecological_gl + r.reserved_gl() > r.river_gl
                || r.land_store_tc + r.land_tc != before.regions[i].carbon_store()
                || r.pressure() != before.climate.pressure()
                || p.metal.end.total() != 800000
                || p.timber.end.total() != 1200000
                || p.gas.end.total() != 1800000
                || p.gas.used > u64::from(plan.energy.gas_limit) * 1000
                || r.food_gap > r.food_need
                || r.home_served + r.power_gap != r.home_need
                || r.harvest + r.stored + food_in + r.food_gap
                    != r.food_need + food_out + r.surplus + r.remaining + r.spoiled
                || r.renewables + h.stored + h.generated + p.gas.used + power_in
                    != r.farm_power
                        + r.home_served
                        + p.produced.ingredients().power
                        + p.recycling_power
                        + h.remaining
                        + r.spill
                        + power_out
            {
                return Err(Error::Balance("world regional ledger"));
            }
        }
        Ok(())
    }
}

pub(crate) fn flows(matrix: &[[u64; 3]; 3], i: usize) -> (u64, u64) {
    (
        matrix.iter().map(|row| row[i]).sum(),
        matrix[i].iter().sum(),
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct World {
    year: u32,
    climate: Climate,
    scenario: Scenario,
    regions: [Region; 3],
    cumulative_tc: u64,
}

impl World {
    pub fn new(pathway: Pathway, weather_seed: Option<u32>) -> Result<Self> {
        Self::open(pathway, weather_seed, Edition::V1)
    }
    pub fn open(pathway: Pathway, weather_seed: Option<u32>, edition: Edition) -> Result<Self> {
        pathway.outside(2025)?;
        Ok(Self {
            year: 2025,
            climate: edition.climate(),
            scenario: Scenario {
                pathway,
                horizon: 2100,
                weather_seed,
            },
            regions: Region::opening(edition),
            cumulative_tc: 0,
        })
    }
    pub fn year(self) -> u32 {
        self.year
    }
    pub fn regions(&self) -> &[Region; 3] {
        &self.regions
    }
    fn carry(&self) -> u64 {
        self.cumulative_tc % 1_000_000
    }
    fn tick(mut self, plan: Plan) -> Result<(Self, Year)> {
        let before = self;
        let year = self.year;
        let outside_mtc = self.scenario.pathway.residual(year, OUTSIDE_MTC)?;
        let pressure = self.climate.pressure();
        let base = self.scenario.drought(year);
        let mut produce = |i: usize| {
            let project = if year.is_multiple_of(5) {
                plan.projects[i]
            } else {
                Project::Hold
            };
            let drought = match i {
                0 => base,
                1 => (base + 2) % 5,
                _ => (base + 1) % 5,
            };
            self.regions[i].produce(plan, project, drought, pressure)
        };
        let mut regions = [produce(0)?, produce(1)?, produce(2)?];
        let transfer = if plan.trade {
            Trade::settle(&mut regions, year)
        } else {
            Trade::default()
        };
        for (region, row) in self.regions.iter_mut().zip(&mut regions) {
            region.finish(row, (year + 1).is_multiple_of(5), plan);
        }
        self.cumulative_tc += regions.iter().map(Account::emitted_tc).sum::<u64>();
        let sector_mtc = self.cumulative_tc / 1_000_000 - before.cumulative_tc / 1_000_000;
        let weather = self.climate.step(Emissions {
            year,
            sector_mtc,
            outside_mtc,
        })?;
        self.climate = weather.climate;
        self.year += 1;
        let row = Year {
            regions,
            transfer,
            weather,
            cumulative_tc: self.cumulative_tc,
            carry_tc: self.carry(),
        };
        row.audit(&before, &self, plan)?;
        Ok((self, row))
    }

    pub fn council(mut self, plan: Plan) -> Result<(Self, Vec<Year>)> {
        if self.year >= 2100 {
            return Err(Error::Invalid("World campaign complete"));
        }
        for (i, project) in plan.projects.iter().enumerate() {
            if !self.regions[i].allows(*project) {
                if self.regions[i].caretaker() {
                    return Err(Error::Refused(format!(
                        "{} is under caretaker control. Hold construction this term.",
                        NAMES[i]
                    )));
                }
                return Err(Error::Refused(format!(
                    "{} lacks the capacity or land for this project, or has already built it.",
                    NAMES[i]
                )));
            }
        }
        let mut rows = Vec::with_capacity(5);
        for _ in 0..5 {
            let (next, row) = self.tick(plan)?;
            self = next;
            rows.push(row);
        }
        Ok((self, rows))
    }
}

pub fn replay(campaign: &Campaign) -> Result<(World, Vec<Year>)> {
    if campaign.plans.len() > 15 {
        return Err(Error::Invalid("At most fifteen world councils"));
    }
    let mut world = World::open(campaign.pathway, campaign.weather_seed, campaign.edition)?;
    let mut rows = Vec::with_capacity(campaign.plans.len() * 5);
    for &plan in &campaign.plans {
        let (next, period) = world.council(plan)?;
        world = next;
        rows.extend(period);
    }
    Ok((world, rows))
}
