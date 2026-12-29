//! A district downstream of World v1 irrigation. Only residual discharge
//! enters this service. Salvage is in tonnes and separate from industry.
use crate::{Error, Result, world::Year};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Maintenance {
    Repair,
    Replace,
    None,
}

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Policy {
    pub start: u32,
    pub maintenance: Maintenance,
    pub shipments: bool,
    pub restore: bool,
    pub passage: bool,
}
impl Default for Policy {
    fn default() -> Self {
        Self {
            start: 2025,
            maintenance: Maintenance::Repair,
            shipments: true,
            restore: true,
            passage: true,
        }
    }
}
#[derive(Default, Clone, Copy)]
enum Gate {
    #[default]
    Absent,
    Building(u32),
    Active {
        until: u32,
        repaired: bool,
    },
}
#[derive(Default)]
struct District {
    yard: u64,
    foundry: u64,
    scrap: u64,
    transit: [u64; 2],
    gate: Gate,
    storage: u64,
}

#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Steel {
    pub yard: u64,
    pub foundry: u64,
    pub transit: u64,
    pub scrap: u64,
    pub building: u64,
    pub installed: u64,
    pub sent: u64,
    pub arrived: u64,
    pub recovered: u64,
    pub committed: u64,
    pub retired: u64,
    pub event: &'static str,
    pub due: Option<u32>,
}
impl Steel {
    pub fn total(self) -> u64 {
        self.yard + self.foundry + self.transit + self.scrap + self.building + self.installed
    }
}
impl District {
    fn steel(&mut self, year: u32, policy: Policy) -> Result<Steel> {
        let arrived = self.transit[0];
        let recovered = self.scrap.min(120);
        self.yard += arrived + recovered;
        self.scrap -= recovered;
        let sent = if policy.shipments
            && policy.maintenance != Maintenance::None
            && year >= policy.start
        {
            self.foundry.min(300)
        } else {
            0
        };
        self.foundry -= sent;
        self.transit = [self.transit[1], sent];
        let (mut committed, mut retired, mut event) = (0, 0, "Idle");
        match self.gate {
            Gate::Building(open) if year == open => {
                self.gate = Gate::Active {
                    until: year + 10,
                    repaired: false,
                };
                event = "Commissioned";
            }
            Gate::Active { until, repaired } if year == until => {
                if !repaired && policy.maintenance == Maintenance::Repair && self.yard >= 120 {
                    self.gate = Gate::Active {
                        until: year + 5,
                        repaired: true,
                    };
                    committed = 120;
                    self.scrap += 120;
                    self.yard -= 120;
                    event = "Repaired";
                } else {
                    self.gate = Gate::Absent;
                    retired = 600;
                    self.scrap += retired;
                    event = "Retired";
                }
            }
            Gate::Building(_) => event = "Under construction",
            Gate::Active { .. } => event = "In service",
            Gate::Absent => {}
        }
        if matches!(self.gate, Gate::Absent)
            && year >= policy.start
            && policy.maintenance != Maintenance::None
        {
            if self.yard >= 600 {
                self.gate = Gate::Building(year + 2);
                committed = 600;
                self.yard -= 600;
                event = if retired > 0 {
                    "Retired and rebuilding"
                } else {
                    "Construction started"
                };
            } else if retired == 0 {
                event = "Waiting for steel";
            }
        }
        let (building, installed, due) = match self.gate {
            Gate::Absent => (0, 0, None),
            Gate::Building(open) => (600, 0, Some(open)),
            Gate::Active { until, .. } => (0, 600, Some(until)),
        };
        let row = Steel {
            yard: self.yard,
            foundry: self.foundry,
            transit: self.transit.iter().sum(),
            scrap: self.scrap,
            building,
            installed,
            sent,
            arrived,
            recovered,
            committed,
            retired,
            event,
            due,
        };
        if row.total() != 1500 {
            return Err(Error::Balance("district steel"));
        }
        Ok(row)
    }
    fn water(&mut self, annual: &Year, policy: Policy, active: bool) -> Result<Water> {
        let a = annual.regions[0];
        let inflow = a
            .river_gl
            .checked_sub(a.ecological_gl + a.irrigation_gl + a.reserved_gl())
            .ok_or(Error::Balance("district inlet"))?;
        let opening = self.storage;
        let intake = (inflow / 4).min(50);
        let upstream_out = inflow - intake;
        let retained = if active {
            upstream_out.saturating_sub(140).min(200 - opening)
        } else {
            0
        };
        let released = if active {
            opening.min(140_u64.saturating_sub(upstream_out)).min(80)
        } else {
            opening
        };
        self.storage = opening + retained - released;
        let downstream = upstream_out + released - retained;
        let settlement = downstream.min(80);
        let outlet = downstream - settlement;
        let age = if policy.restore {
            annual.weather.year.saturating_sub(policy.start)
        } else {
            0
        };
        let connected = age >= 5 && (!active || policy.passage);
        let habitat =
            (a.habitat_score / 2 + outlet.min(60) / 2 + if connected { 20 } else { 0 }).min(100);
        if opening + inflow != self.storage + intake + settlement + outlet || self.storage > 200 {
            return Err(Error::Balance("district river"));
        }
        Ok(Water {
            inflow,
            opening,
            intake,
            upstream_out,
            retained,
            released,
            closing: self.storage,
            downstream,
            settlement,
            outlet,
            age,
            connected,
            habitat,
        })
    }
}

#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Water {
    pub inflow: u64,
    pub opening: u64,
    pub intake: u64,
    pub upstream_out: u64,
    pub retained: u64,
    pub released: u64,
    pub closing: u64,
    pub downstream: u64,
    pub settlement: u64,
    pub outlet: u64,
    pub age: u32,
    pub connected: bool,
    pub habitat: u64,
}
#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Vote {
    pub benefits: [u64; 4],
    pub costs: [u64; 4],
    pub support: [bool; 4],
    pub votes: usize,
}
#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Annual {
    pub year: u32,
    pub steel: Steel,
    pub water: Water,
    pub work: u64,
    pub services: u64,
    pub votes: [Vote; 2],
}
// Service credits are claims on the district's output. No change of owner
// can create water. Assign the rounding remainder to the last group.
fn distribute(total: u64, weights: [u64; 3]) -> [u64; 4] {
    let [a, b, c] = weights.map(|n| total * n / 100);
    [a, b, c, total - a - b - c]
}
fn vote(services: u64, work: u64, concession: bool) -> Vote {
    let benefits = distribute(
        services,
        if concession {
            [15, 35, 40]
        } else {
            [30, 25, 20]
        },
    );
    let costs = distribute(
        work,
        if concession {
            [35, 20, 10]
        } else {
            [25, 25, 30]
        },
    );
    let support = std::array::from_fn(|i| benefits[i] >= costs[i] + [12, 12, 10, 10][i]);
    Vote {
        benefits,
        costs,
        support,
        votes: support.iter().filter(|&&b| b).count(),
    }
}
pub fn run(rows: &[Year], policy: Policy) -> Result<Vec<Annual>> {
    if !(2025..2100).contains(&policy.start) || !policy.start.is_multiple_of(5) || rows.len() != 75
    {
        return Err(Error::Invalid(
            "Choose a council from 2025 through 2095 and a full projection",
        ));
    }
    let mut district = District {
        yard: 600,
        foundry: 900,
        ..District::default()
    };
    let mut out = Vec::with_capacity(75);
    for (n, row) in rows.iter().enumerate() {
        let year = row.weather.year;
        if year != 2025 + n as u32 {
            return Err(Error::Balance("district clock"));
        }
        let steel = district.steel(year, policy)?;
        let active = steel.installed > 0;
        let water = district.water(row, policy, active)?;
        let work = steel.committed / 5
            + steel.retired / 20
            + steel.sent / 30
            + 40 * u64::from(policy.restore && year == policy.start)
            + (12 + 8 * u64::from(policy.passage)) * u64::from(active);
        let services = water.intake + water.settlement + water.habitat / 2;
        let votes = [vote(services, work, false), vote(services, work, true)];
        out.push(Annual {
            year,
            steel,
            water,
            work,
            services,
            votes,
        });
    }
    Ok(out)
}

pub fn study(rows: &[Year], policy: Policy) -> Result<Value> {
    let years = run(rows, policy)?;
    let mut comparisons = Vec::new();
    for maintenance in [Maintenance::Repair, Maintenance::Replace, Maintenance::None] {
        let history = run(
            rows,
            Policy {
                maintenance,
                ..policy
            },
        )?;
        let sum = |f: fn(&Annual) -> u64| history.iter().map(f).sum::<u64>();
        comparisons.push(json!({"maintenance":maintenance,
            "first":history.iter().find(|r|r.steel.installed>0).map(|r|r.year),
            "operating":sum(|r|u64::from(r.steel.installed>0)),
            "metal":sum(|r|r.steel.committed),"work":sum(|r|r.work),
            "settlement":sum(|r|r.water.settlement),"outlet":sum(|r|r.water.outlet),
            "habitat":sum(|r|r.water.habitat)/75,
            "majorities":([0,1].map(|i|history.iter().filter(|r|r.votes[i].votes>=3).count()))
        }));
    }
    let dry = years.iter().min_by_key(|r| r.water.inflow).map(|r| r.year);
    let wet = years.iter().max_by_key(|r| r.water.inflow).map(|r| r.year);
    Ok(json!({"years":years,"policy":policy,"comparisons":comparisons,"dry":dry,"wet":wet}))
}
