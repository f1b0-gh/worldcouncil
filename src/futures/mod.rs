//! Read-only experiments over replayable decisions. Only the original world
//! reducer can change the player's journal.
use crate::{
    Error, Result,
    climate::Pathway,
    world::{
        Campaign, Plan, Project, Year,
        report::{self, Summary},
        view::{self, Action, Forecast},
    },
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
pub mod atlas;
pub mod harbor;
pub mod renewal;
pub mod river;

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Position {
    pub campaign: Campaign,
    pub draft: Option<Plan>,
}
impl Position {
    pub(crate) fn forecast(&self) -> Result<Forecast> {
        view::resolve(
            self.campaign.clone(),
            self.draft.map(|plan| Action::Preview { plan }),
        )
    }
    fn capture(f: &Forecast) -> Self {
        Self {
            campaign: f.campaign.clone(),
            draft: (f.state.year() < 2100).then_some(f.plan),
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Answer {
    year: u32,
    grain: u64,
    freight: u64,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", deny_unknown_fields)]
pub enum Task {
    Pin {
        position: Position,
    },
    Ports {
        side: usize,
        answer: Option<Answer>,
    },
    Harbor {
        edition: Option<crate::world::Edition>,
        phase: harbor::Phase,
        side: usize,
        answer: Option<harbor::Answer>,
    },
    Renewal {
        edition: Option<crate::world::Edition>,
        phase: renewal::Phase,
        #[serde(default)]
        side: usize,
    },
    Branch {
        pair: [Position; 2],
        side: usize,
        edit: Option<Action>,
    },
    River {
        position: Position,
        policy: river::Policy,
    },
    Atlas {
        pathway: Pathway,
        priority: atlas::Priority,
    },
    Trial {
        pathway: Pathway,
        seed: u32,
        strategy: atlas::Strategy,
    },
}

pub fn ports(seed: Option<u32>) -> [Campaign; 2] {
    let mut with = report::strategy(Pathway::Rise, 1);
    with.weather_seed = seed;
    let mut without = with.clone();
    without.plans[5].projects = [Project::Hold; 3];
    [with, without]
}

pub fn first_shipment(a: &[Year], b: &[Year]) -> Option<u32> {
    a.iter()
        .zip(b)
        .find(|(x, y)| x.transfer.food != y.transfer.food)
        .map(|(x, _)| x.weather.year)
}

fn lesson(edition: Option<crate::world::Edition>) -> Result<crate::world::Edition> {
    use crate::world::Edition;
    match edition {
        Some(Edition::V1) => Err(Error::Invalid(
            "This lesson requires an edition with renewals",
        )),
        Some(edition) => Ok(edition),
        None => Ok(Edition::V2),
    }
}

pub fn explore(task: Task) -> Result<Value> {
    match task {
        Task::Harbor {
            edition,
            phase,
            side,
            answer,
        } => harbor::study(lesson(edition)?, phase, side, answer),
        Task::Renewal {
            edition,
            phase,
            side,
        } => renewal::study(lesson(edition)?, phase, side),
        Task::Ports { side, answer } => {
            let [a, b] = ports(None);
            compare(
                [view::resolve(a, None)?, view::resolve(b, None)?],
                side,
                Comparison::Ports(answer),
            )
        }
        Task::Pin { position } => compare(
            [position.forecast()?, position.forecast()?],
            1,
            Comparison::Pinned,
        ),
        Task::Branch {
            pair: [left, right],
            side,
            edit,
        } => {
            if left.campaign.pathway != right.campaign.pathway
                || left.campaign.weather_seed != right.campaign.weather_seed
                || left.campaign.edition != right.campaign.edition
            {
                return Err(Error::Invalid(
                    "Branches must share rules, pathway and weather",
                ));
            }
            let a = left.forecast()?;
            let mut b = right.forecast()?;
            if let Some(action) = edit {
                if side != 1 || matches!(action, Action::Example { .. }) {
                    return Err(Error::Invalid("Only the alternate branch can be edited"));
                }
                b = view::resolve(right.campaign, Some(action))?;
            }
            compare([a, b], side, Comparison::Pinned)
        }
        Task::River { position, policy } => {
            let projection = position.forecast()?;
            Ok(json!({"view":{"river":river::study(&projection.rows,policy)?}}))
        }
        Task::Atlas { pathway, priority } => {
            Ok(json!({"view":{"atlas":atlas::advice(pathway,priority,32)?}}))
        }
        Task::Trial {
            pathway,
            seed,
            strategy,
        } => {
            let mut result = view::view(atlas::schedule(pathway, seed, strategy), None)?;
            result["view"]["trial"] = json!({"strategy":strategy,"seed":seed});
            Ok(result)
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Food {
    harvest: u64,
    local: u64,
    stored: u64,
    spoiled: u64,
    usable: u64,
    reserve_used: u64,
    imports: u64,
    exports: u64,
    need: u64,
    gap: u64,
    closing: u64,
    surplus: u64,
    incoming: [u64; 3],
    outgoing: [u64; 3],
    limits: [u64; 3],
}
fn food(row: &Year, i: usize, trade: bool) -> Result<Food> {
    let a = &row.regions[i];
    let (imports, exports) = crate::world::flows(&row.transfer.food, i);
    let usable = a
        .stored
        .checked_sub(a.spoiled)
        .ok_or(Error::Balance("spoilage"))?;
    let local = a.harvest.min(a.food_need);
    let reserve_used = usable.min(a.food_need - local);
    if local + reserve_used + imports + a.food_gap != a.food_need
        || local + reserve_used + exports + a.remaining + a.surplus != a.harvest + usable
    {
        return Err(Error::Balance("local food attribution"));
    }
    Ok(Food {
        harvest: a.harvest,
        local,
        stored: a.stored,
        spoiled: a.spoiled,
        usable,
        reserve_used,
        imports,
        exports,
        need: a.food_need,
        gap: a.food_gap,
        closing: a.remaining,
        surplus: a.surplus,
        incoming: std::array::from_fn(|j| row.transfer.food[j][i]),
        outgoing: row.transfer.food[i],
        limits: std::array::from_fn(|j| {
            if i == j || !trade {
                0
            } else if a.port && row.regions[j].port {
                3000
            } else {
                1200
            }
        }),
    })
}
fn decision(f: &Forecast, k: usize) -> Plan {
    f.campaign.plans.get(k).copied().unwrap_or_else(|| {
        if k == f.campaign.plans.len() {
            f.plan
        } else {
            f.plan.continuing()
        }
    })
}
fn ledger(f: &Forecast) -> Result<Vec<Value>> {
    f.rows.iter().enumerate().map(|(index,row)|{
        let trade=decision(f,index/5).trade;
        let phase=match (index/5).cmp(&f.campaign.plans.len()){
            std::cmp::Ordering::Less=>"Adopted",std::cmp::Ordering::Equal=>"Draft",std::cmp::Ordering::Greater=>"Projection",
        };
        Ok(json!({"year":row.weather.year,"phase":phase,"regions":[food(row,0,trade)?,food(row,1,trade)?,food(row,2,trade)?]}))
    }).collect()
}
enum Comparison {
    Pinned,
    Harbor,
    Ports(Option<Answer>),
    Renewal([&'static str; 2]),
}
fn compare(pair: [Forecast; 2], side: usize, mode: Comparison) -> Result<Value> {
    let active = pair.get(side).ok_or(Error::Invalid("Unknown branch"))?;
    let mut result = view::display(active)?;
    let [a, b] = &pair;
    let first = first_shipment(&a.rows, &b.rows);
    let different: Vec<_> = (0..15)
        .filter(|&k| decision(a, k) != decision(b, k))
        .map(|k| 2025 + k * 5)
        .collect();
    let summaries = pair.each_ref().map(|f| Summary::from_rows(&f.rows));
    let titles = match mode {
        Comparison::Pinned => ["Pinned", "Alternate"],
        Comparison::Harbor => ["Renew", "Let expire"],
        Comparison::Ports(_) => ["With ports", "No ports"],
        Comparison::Renewal(titles) => titles,
    };
    let example = matches!(mode, Comparison::Ports(_) | Comparison::Harbor);
    let editable = matches!(mode, Comparison::Pinned) && side == 1;
    let check = if let Comparison::Ports(Some(attempt)) = mode {
        let with = food(&a.rows[73], 0, true)?;
        let without = food(&b.rows[73], 0, true)?;
        Some(json!({"year":Some(attempt.year)==summaries[1].first_gap,
            "grain":Some(attempt.grain)==with.reserve_used.checked_sub(without.reserve_used),
            "freight":Some(attempt.freight)==with.imports.checked_sub(without.imports)}))
    } else {
        None
    };
    result["view"]["comparison"] = json!({
        "side":side,"example":example,"editable":editable,
        "pair":pair.each_ref().map(Position::capture),
        "titles":titles,
        "firstShipment":first,"decisions":different,"summaries":summaries,
        "accounts":[ledger(a)?,ledger(b)?],"check":check
    });
    Ok(result)
}
