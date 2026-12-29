//! Annual water, power, material and political accounts. A State is only
//! constructed by opening or by advancing an audited, feasible council plan.
use crate::{
    Error, Result,
    climate::{Climate, Pathway, Scenario},
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Project {
    Wind,
    Restore,
    Cultivate,
    Irrigate,
    Homes,
    Recover,
}
use Project::*;
pub const PROJECTS: [Project; 6] = [Wind, Restore, Cultivate, Irrigate, Homes, Recover];

impl Project {
    pub fn name(self) -> &'static str {
        match self {
            Wind => "Coastal wind",
            Restore => "Return the tide",
            Cultivate => "Extend the terraces",
            Irrigate => "Shared canals",
            Homes => "Passive cooling",
            Recover => "Food cooperatives",
        }
    }
    pub fn price(self) -> (u32, u32) {
        match self {
            Wind => (2, 3),
            Restore | Cultivate => (1, 0),
            Irrigate | Homes => (2, 2),
            Recover => (2, 1),
        }
    }
}
pub fn projects(mask: u32) -> Vec<Project> {
    PROJECTS
        .into_iter()
        .filter(|p| mask & (1 << (*p as u32)) != 0)
        .collect()
}
pub fn label(ids: &[Project]) -> String {
    ids.iter().map(|p| p.name()).collect::<Vec<_>>().join(" + ")
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mill {
    Idle,
    Mine,
    Recycle,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum First {
    Homes,
    Farms,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Policy {
    pub mill: Mill,
    pub cap: u32,
    pub first: First,
}
impl Default for Policy {
    fn default() -> Self {
        Self {
            mill: Mill::Idle,
            cap: 8,
            first: First::Homes,
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub projects: Vec<Project>,
    pub policy: Policy,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Land {
    pub fields: u32,
    pub marsh: u32,
    pub open: u32,
    pub young: u32,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    #[serde(skip)]
    pub scenario: Scenario,
    pub year: u32,
    pub land: Land,
    pub wind: Vec<u32>,
    pub ore: u32,
    pub metal: u32,
    pub scrap: u32,
    pub gas: u32,
    pub carbon: u32,
    pub support: u32,
    pub food_gap: u32,
    pub power_gap: u32,
    pub homes: bool,
    pub irrigate: bool,
    pub recover: bool,
    pub policy: Policy,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub climate: Option<Climate>,
}
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize)]
pub struct Cost {
    pub votes: u32,
    pub metal: u32,
    pub open: u32,
    pub reclaimed: bool,
    pub reasons: Vec<String>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Year {
    pub year: u32,
    pub drought: u32,
    pub warming: u32,
    pub river: u32,
    pub water_used: u32,
    pub renewable: u32,
    pub ceiling: u32,
    pub used: u32,
    pub fuel: u32,
    pub processed: bool,
    pub mill_power: u32,
    pub mill_water: u32,
    pub farms: u32,
    pub fields: u32,
    pub irrigable: u32,
    pub homes: u32,
    pub demand: u32,
    pub harvest: u32,
    pub need: u32,
    pub food_gap: u32,
    pub power_gap: u32,
    pub mature: u32,
    pub retired: u32,
    pub support_before: u32,
    pub support: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub climate: Option<Climate>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Run {
    pub end: State,
    pub years: Vec<Year>,
    pub cost: Cost,
}

impl State {
    pub fn opening(scenario: Scenario) -> Result<Self> {
        scenario.validate()?;
        Ok(Self {
            scenario,
            year: 2025,
            land: Land {
                fields: 11,
                marsh: 6,
                open: 4,
                young: 0,
            },
            wind: vec![2029, 2034, 2039],
            ore: 22,
            metal: 4,
            scrap: 3,
            gas: 120,
            carbon: 0,
            support: 65,
            food_gap: 0,
            power_gap: 0,
            homes: false,
            irrigate: false,
            recover: false,
            policy: Policy::default(),
            climate: (scenario.pathway != Pathway::Legacy).then(Climate::default),
        })
    }
    pub fn done(&self) -> bool {
        self.year == self.scenario.horizon
    }
    pub fn votes(&self) -> u32 {
        match self.support {
            0..40 => 2,
            40..75 => 3,
            _ => 4,
        }
    }
    pub fn pressure(&self) -> u32 {
        self.climate.map_or(self.carbon / 50, Climate::pressure)
    }
    fn completed(&self, p: Project) -> bool {
        match p {
            Irrigate => self.irrigate,
            Homes => self.homes,
            Recover => self.recover,
            _ => false,
        }
    }
    pub fn audit(&self) -> Result<()> {
        self.scenario.validate()?;
        let l = &self.land;
        let installed = 3 * self.wind.len() as u64
            + 2 * u64::from(self.irrigate)
            + 2 * u64::from(self.homes)
            + u64::from(self.recover);
        if u64::from(l.fields)
            + u64::from(l.marsh)
            + u64::from(l.open)
            + u64::from(l.young)
            + self.wind.len() as u64
            != 24
            || u64::from(self.ore) + u64::from(self.metal) + u64::from(self.scrap) + installed != 38
            || u64::from(self.gas) + u64::from(self.carbon) != 120
            || self.support > 100
            || !(2025..=self.scenario.horizon).contains(&self.year)
            || self.wind.iter().any(|&y| y <= self.year)
            || self.climate.is_some() != (self.scenario.pathway != Pathway::Legacy)
        {
            return Err(Error::Balance("inherited stocks"));
        }
        Ok(())
    }
    pub fn cost(&self, ids: &[Project]) -> Cost {
        let mut c = Cost::default();
        for (i, p) in ids.iter().enumerate() {
            if ids[..i].contains(p) {
                c.reasons.push("Repeated project.".into());
                return c;
            }
            let (v, m) = p.price();
            c.votes += v;
            c.metal += m;
        }
        c.reclaimed = ids.contains(&Cultivate) && self.land.open == 0;
        c.open =
            u32::from(ids.contains(&Wind)) + u32::from(ids.contains(&Cultivate) && !c.reclaimed);
        if self.done() {
            c.reasons.push("The planning horizon has ended.".into());
        }
        if ids.iter().any(|&p| self.completed(p)) {
            c.reasons.push("Already in service.".into());
        }
        if c.votes > self.votes() {
            c.reasons.push(format!(
                "Need {} more council votes.",
                c.votes - self.votes()
            ));
        }
        if c.metal > self.metal {
            c.reasons
                .push(format!("Need {} more ready metal.", c.metal - self.metal));
        }
        if c.open > self.land.open {
            c.reasons.push("No open plot available.".into());
        }
        if c.reclaimed && self.land.marsh == 0 {
            c.reasons.push("No marsh left to reclaim.".into());
        }
        if ids.contains(&Restore) && self.land.fields == 0 {
            c.reasons.push("No field left to restore.".into());
        }
        c
    }
    pub fn legal(&self) -> Vec<u32> {
        if self.done() {
            return Vec::new();
        }
        (1..64)
            .filter(|&m| self.cost(&projects(m)).reasons.is_empty())
            .collect()
    }
    pub fn options(&self, baseline: &Self) -> (Vec<u32>, Vec<String>, Vec<String>) {
        let legal = self.legal();
        let mut opened = vec![];
        let mut closed = vec![];
        if !self.done() {
            for m in 1..64 {
                let ids = projects(m);
                if ids.iter().any(|&p| self.completed(p)) {
                    continue;
                }
                let old = baseline.cost(&ids).reasons.is_empty();
                match (old, legal.contains(&m)) {
                    (false, true) => opened.push(label(&ids)),
                    (true, false) => closed.push(format!(
                        "{} · {}",
                        label(&ids),
                        self.cost(&ids).reasons.join(" ")
                    )),
                    _ => {}
                }
            }
        }
        (legal, opened, closed)
    }
    pub fn unchanged(&self) -> Plan {
        Plan {
            projects: vec![],
            policy: self.policy,
        }
    }
    pub fn plan(&self, plan: &Plan) -> Result<Run> {
        self.audit()?;
        if !self.year.is_multiple_of(5) || !matches!(plan.policy.cap, 0 | 4 | 8) {
            return Err(Error::Invalid("Invalid policy or council year"));
        }
        let cost = self.cost(&plan.projects);
        if !cost.reasons.is_empty() {
            return Err(Error::Refused(cost.reasons.join(" ")));
        }
        let mut next = self.clone();
        next.policy = plan.policy;
        next.metal -= cost.metal;
        next.land.open -= cost.open;
        for p in &plan.projects {
            match p {
                Wind => next.wind.push(next.year + 20),
                Restore => {
                    next.land.fields -= 1;
                    next.land.young += 1;
                }
                Cultivate => {
                    next.land.fields += 1;
                    if cost.reclaimed {
                        next.land.marsh -= 1;
                    }
                }
                Irrigate => next.irrigate = true,
                Homes => next.homes = true,
                Recover => next.recover = true,
            }
        }
        next.audit()?;
        let years = (0..5).map(|_| next.tick()).collect::<Result<_>>()?;
        Ok(Run {
            end: next,
            years,
            cost,
        })
    }
    fn tick(&mut self) -> Result<Year> {
        // All stocks have been audited. Production is bounded by 24 plots and
        // 120 gas units, and a campaign lasts at most 75 ticks.
        let year = self.year;
        let t = year - 2025;
        let drought = self.scenario.drought(year);
        let warming = self.pressure();
        let mature = self.land.marsh;
        let fields = self.land.fields;
        let river = (12 + mature / 4).saturating_sub(drought + warming);
        let renewable = 4 + 4 * self.wind.len() as u32;
        let ceiling = renewable + self.policy.cap.min(self.gas);
        let (mill_power, mill_water) = match self.policy.mill {
            Mill::Mine if self.ore > 0 && river >= 2 => {
                let power = if self.ore <= 12 { 4 } else { 2 };
                if ceiling >= power {
                    self.ore -= 1;
                    (power, 2)
                } else {
                    (0, 0)
                }
            }
            Mill::Recycle if self.scrap > 0 && ceiling >= 1 => {
                self.scrap -= 1;
                (1, 0)
            }
            _ => (0, 0),
        };
        let processed = mill_power > 0;
        self.metal += u32::from(processed);
        let bonus = if self.irrigate && river > mill_water {
            2
        } else {
            0
        };
        let irrigable = fields.min(river - mill_water + bonus);
        let demand = 8 + t / 10 + warming - 2 * u32::from(self.homes);
        let power = ceiling - mill_power;
        let farms = irrigable.min(match self.policy.first {
            First::Homes => power.saturating_sub(demand),
            First::Farms => power,
        });
        let homes = demand.min(power - farms);
        let water_used = mill_water
            + if farms == 0 {
                0
            } else {
                farms.saturating_sub(bonus).max(1)
            };
        let used = mill_power + farms + homes;
        let fuel = used.saturating_sub(renewable);
        let harvest = 3 * farms + mature.saturating_sub(4);
        let need = 30 + t / 5 - 3 * u32::from(self.recover);
        let food_gap = need.saturating_sub(harvest);
        let power_gap = demand - homes;
        if water_used > river || used > ceiling || fuel > self.policy.cap || fuel > self.gas {
            return Err(Error::Balance("annual flows"));
        }
        let support_before = self.support;
        self.support = (support_before + 2)
            .saturating_sub(food_gap.min(8) + 2 * power_gap + u32::from(mature < 5))
            .min(100);
        self.gas -= fuel;
        self.carbon += fuel;
        self.food_gap = self
            .food_gap
            .checked_add(food_gap)
            .ok_or(Error::Balance("food"))?;
        self.power_gap = self
            .power_gap
            .checked_add(power_gap)
            .ok_or(Error::Balance("power"))?;
        if let Some(climate) = &mut self.climate {
            climate.advance(year, fuel, self.scenario.pathway)?;
        }
        self.year += 1;
        let before = self.wind.len();
        self.wind.retain(|&expiry| expiry > self.year);
        let retired = (before - self.wind.len()) as u32;
        self.scrap += 3 * retired;
        self.land.open += retired;
        if self.year.is_multiple_of(5) {
            self.land.marsh += self.land.young;
            self.land.young = 0;
        }
        self.audit()?;
        Ok(Year {
            year,
            drought,
            warming,
            river,
            water_used,
            renewable,
            ceiling,
            used,
            fuel,
            processed,
            mill_power,
            mill_water,
            farms,
            fields,
            irrigable,
            homes,
            demand,
            harvest,
            need,
            food_gap,
            power_gap,
            mature,
            retired,
            support_before,
            support: self.support,
            climate: self.climate,
        })
    }
}
pub fn replay(scenario: Scenario, commands: &[Plan]) -> Result<Vec<Run>> {
    let mut state = State::opening(scenario)?;
    commands
        .iter()
        .map(|plan| {
            let run = state.plan(plan)?;
            state = run.end.clone();
            Ok(run)
        })
        .collect()
}
impl Year {
    pub fn constraint(&self) -> &'static str {
        if self.power_gap > 0 && self.food_gap == 0 {
            "Household power"
        } else if self.farms < self.irrigable {
            "Grid capacity"
        } else if self.irrigable < self.fields {
            "River flow"
        } else if self.food_gap > 0 {
            "Productive land"
        } else {
            "Needs covered"
        }
    }
}
