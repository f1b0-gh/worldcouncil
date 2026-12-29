//! The browser submits a policy journal and a single action. Projections run
//! on a copy and never enter the journal. Only the Rust reducer adopts plans.
use super::{
    Campaign, Edition, NAMES, PROJECTS, Plan, Year, replay,
    report::{self, Summary},
};
use crate::{Error, Result, climate::Pathway};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", deny_unknown_fields)]
pub enum Action {
    Preview { plan: Plan },
    Adopt { plan: Plan },
    Undo,
    Example { pathway: Pathway, conserve: bool },
}

fn show_year(y: &Year) -> Value {
    let c = y.weather.climate;
    let regions=y.regions.map(|r| {
        let p=r.production;
        json!({
            "population":r.people,"food":r.harvest,"need":r.food_need,"foodGap":r.food_gap,
            "home":r.home_served,"demand":r.home_need,"powerGap":r.power_gap,"habitat":r.habitat_score,
            "land":r.land,"river":r.river_gl,"water":r.irrigation_gl,"ecological":r.ecological_gl,"restoration":r.restoration,
            "grain":r.remaining,"stored":r.stored,"spoiled":r.spoiled,"surplus":r.surplus,
            "farmPower":r.farm_power,"clean":r.renewables,"hydro":p.hydro.generated,
            "gas":p.gas.used,"metal":p.metal.end.high,"timber":p.timber.end.high,"fuel":p.gas.end.high,
            "industry":p.produced,"requested":p.request,"limit":p.binding,"recovered":p.metal.recovered,
            "emissions":r.emitted_tc(),"landCarbon":r.land_tc,"support":r.support,"capacity":r.capacity,
            "port":r.port,"drought":r.drought
        })
    });
    json!({"year":y.weather.year,"population":y.population(),"heat":y.weather.opening_pressure,
        "foodGap":y.food_gap(),"powerGap":y.power_gap(),"transfer":y.transfer,
        "regions":regions,"emissions":y.emissions(),"carry":y.carry_tc,
        "outside":c.outside,"sector":c.sector,"surface":c.surface,"ppm":c.milli_ppm})
}

pub(crate) fn resolve(mut campaign: Campaign, action: Option<Action>) -> Result<Forecast> {
    let mut draft = None;
    if campaign.plans.len() > 15 {
        return Err(Error::Invalid("At most fifteen world councils"));
    }
    match action {
        Some(Action::Preview { plan }) => draft = Some(plan),
        Some(Action::Adopt { plan }) => campaign.plans.push(plan),
        Some(Action::Undo) => {
            draft = Some(
                campaign
                    .plans
                    .pop()
                    .ok_or(Error::Invalid("No adopted council to undo"))?,
            );
        }
        Some(Action::Example { pathway, conserve }) => {
            campaign = if campaign.edition != Edition::V1 {
                report::maintained_for(pathway, conserve, campaign.edition)?
            } else {
                report::strategy(pathway, if conserve { 1 } else { 2 })
            };
        }
        None => {}
    }
    let (state, mut rows) = replay(&campaign)?;
    let year = state.year();
    let done = year == 2100;
    let plan = draft.unwrap_or_else(|| {
        campaign
            .plans
            .last()
            .copied()
            .unwrap_or_default()
            .continuing()
    });
    let mut next = state;
    if !done || draft.is_some() {
        let (mut projection, period) = state.council(plan)?;
        next = projection;
        rows.extend(period);
        while projection.year() < 2100 {
            let (next, period) = projection.council(plan.continuing())?;
            projection = next;
            rows.extend(period);
        }
    }
    Ok(Forecast {
        campaign,
        plan,
        state,
        next,
        rows,
    })
}

pub(crate) struct Forecast {
    pub campaign: Campaign,
    pub plan: Plan,
    pub state: super::World,
    next: super::World,
    pub rows: Vec<Year>,
}

pub fn view(campaign: Campaign, action: Option<Action>) -> Result<Value> {
    display(&resolve(campaign, action)?)
}

/// Both an adopted report and its preview use exactly the same five harvests.
/// The successor supplies actual construction rights after the fifth harvest.
fn term(rows: &[Year], end: usize, successor: &super::World) -> Result<Value> {
    let years = end
        .checked_sub(5)
        .and_then(|i| rows.get(i..end))
        .ok_or(Error::Balance("briefing length"))?;
    let regions = [0,1,2].map(|i| {
        let mut food = 0;
        let mut power = 0;
        let mut severe = 0;
        let mut imports = 0;
        let mut exports = 0;
        for y in years {
            let r = y.regions[i];
            food += r.food_gap;
            power += r.power_gap;
            severe += u32::from(r.food_gap*10 >= r.food_need);
            let (incoming,outgoing) = super::flows(&y.transfer.food,i);
            imports += incoming;
            exports += outgoing;
        }
        let r = years[4].regions[i];
        let next = successor.regions()[i];
        let prior = end.checked_sub(6).map(|k|rows[k].regions[i].support);
        json!({"food":food,"power":power,"imports":imports,"exports":exports,"severe":severe,
            "support":r.support,"priorSupport":prior,"capacity":next.capacity(),"caretaker":next.caretaker(),
            "due":next.expiries(successor.year()).into_iter()
                .filter_map(|(p,year)|(year == successor.year()+5).then_some(p)).collect::<Vec<_>>()})
    });
    Ok(json!({"year":years[0].weather.year,"regions":regions}))
}

// The handover judges only the last term and the works still available in 2100.
fn readiness(rows: &[Year], i: usize, region: super::Region) -> (&'static str, &'static str) {
    use super::Project;
    let last = rows[74].regions[i];
    let shortages = rows[70..]
        .iter()
        .filter(|y| {
            let a = y.regions[i];
            a.food_gap > 0 || a.power_gap > 0
        })
        .count();
    let works = region.expiries(2100);
    let active = |p| works.iter().any(|(project, _)| *project == p);
    if region.caretaker() {
        ("rebuild", "A caretaker term blocks construction.")
    } else if shortages >= 3 {
        (
            "rebuild",
            "At least three of the last five years had shortages.",
        )
    } else if shortages > 0 {
        ("fragile", "A shortage occurred in the last council term.")
    } else if last.support < 40 {
        ("fragile", "Support below 40 slows construction.")
    } else if !active(Project::Canals) {
        ("fragile", "No drip irrigation survives the handover.")
    } else if last.remaining == 0 && !active(Project::Port) {
        ("fragile", "No grain reserves or active freight port.")
    } else if works.iter().any(|(_, date)| *date == 2105) && region.capacity() < 500 {
        (
            "fragile",
            "Works expire in 2105 with less than 0.5 capacity available.",
        )
    } else {
        (
            "ready",
            "Five years of needs met with irrigation and a food buffer.",
        )
    }
}

pub(crate) fn display(forecast: &Forecast) -> Result<Value> {
    let Forecast {
        campaign,
        plan,
        state,
        next,
        rows,
    } = forecast;
    let year = state.year();
    let done = year == 2100;
    let legal = state
        .regions()
        .map(|region| PROJECTS.map(|p| region.allows(p)));
    let capacity = state.regions().map(|region| region.capacity());
    let active = campaign.edition != Edition::V1;
    let mandates = state
        .regions()
        .iter()
        .zip(next.regions())
        .map(|(r, successor)| {
            json!({
                "costs":PROJECTS.map(|p|r.cost(p)),
                "caretaker":r.caretaker(),"expiry":r.expiries(year),
                "nextCaretaker":successor.caretaker(),"nextCapacity":successor.capacity()
            })
        })
        .collect::<Vec<_>>();
    let pivot = campaign.plans.len() * 5;
    let briefing = if active {
        let adopted = (pivot > 0).then(|| term(rows, pivot, state)).transpose()?;
        let draft = (!done).then(|| term(rows, pivot + 5, next)).transpose()?;
        json!({"adopted":adopted,"draft":draft})
    } else {
        Value::Null
    };
    let handover = if active && year >= 2095 {
        let last = rows.last().ok_or(Error::Balance("missing handover"))?;
        let regions=[0,1,2].map(|i|{
            let r=last.regions[i];
            let after=next.regions()[i];
            let (verdict,reason)=readiness(rows,i,after);
            let works=after.expiries(next.year()).into_iter().map(|(project,expires)|{
                let remaining=expires-next.year();
                json!({"project":project,"expires":expires,"age":super::Region::service_years()-remaining})
            }).collect::<Vec<_>>();
            json!({"verdict":verdict,"reason":reason,"works":works,"support":r.support,"grain":r.remaining,"metal":r.production.metal.end.high,
                "timber":r.production.timber.end.high,"fuel":r.production.gas.end.high,"habitat":after.inherited_land().habitat,
                "capacity":after.capacity(),"caretaker":after.caretaker()})
        });
        json!({"year":next.year(),"adopted":done,"regions":regions})
    } else {
        Value::Null
    };
    let summary = Summary::from_rows(rows);
    let offset = if done { 70 } else { campaign.plans.len() * 5 };
    let council = Summary::from_rows(
        rows.get(offset..offset + 5)
            .ok_or(Error::Balance("world preview length"))?,
    );
    Ok(
        json!({"view":{"edition":match campaign.edition {Edition::V1=>"world-v1",Edition::V2=>"world-v2",Edition::V3=>"world-v3"},"year":year,"done":done,
            "termGaps":rows.as_chunks::<5>().0.iter().map(|term|Summary::from_rows(term).first_gap.is_some()).collect::<Vec<_>>(),
            "waterPerZone":if campaign.edition==Edition::V3 {super::WATER_PER_ZONE}else{0},"handover":handover,"briefing":briefing,"mandates":mandates,"supportCost":if active {plan.support_cost()}else{0},
            "campaign":campaign,"draft":plan,"projects":PROJECTS,"names":NAMES,"legal":legal,"capacity":capacity,
            "summary":summary,"council":council,"years":rows.iter().map(show_year).collect::<Vec<_>>()
        }}),
    )
}
