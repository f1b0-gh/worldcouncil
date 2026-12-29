//! Two linked decisions about one Basin port under current campaign rules.
use super::{Comparison, compare};
use crate::{
    Error, Result,
    climate::Pathway,
    world::{
        self, Campaign, Project,
        report::{self, Summary},
        view,
    },
};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    Vote,
    Review,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Answer {
    year: u32,
    highlands: u64,
    delta: u64,
}

pub(crate) fn schedules() -> Result<[Campaign; 3]> {
    use Project::*;
    let mut renew = report::maintained(Pathway::Rise, true)?;
    for (term, project) in [(1, Hold), (5, Port), (6, Wind), (10, Port), (11, Wind)] {
        renew.plans[term].projects[1] = project;
    }
    let mut lapse = renew.clone();
    lapse.plans[10].projects[1] = Hold;
    let mut skip = lapse.clone();
    skip.plans[5].projects[1] = Hold;
    Ok([renew, lapse, skip])
}

pub(super) fn study(phase: Phase, side: usize, answer: Option<Answer>) -> Result<Value> {
    if side > 1 {
        return Err(Error::Invalid("Unknown port history"));
    }
    let [renew, lapse, skip] = schedules()?;
    if matches!(phase, Phase::Vote) {
        if answer.is_some() {
            return Err(Error::Invalid("Choose renewal before explaining shipments"));
        }
        let mut built = renew;
        built.plans.truncate(10);
        let (state, rows) = world::replay(&built)?;
        let region = state.regions()[1];
        let expiry = region
            .expiries(state.year())
            .into_iter()
            .find_map(|(p, y)| (p == Project::Port).then_some(y))
            .ok_or(Error::Balance("port deadline"))?;
        let (_, held) = world::replay(&skip)?;
        let sent = |years: &[world::Year]| {
            years[25..50]
                .iter()
                .map(|y| world::flows(&y.transfer.food, 1).0)
                .sum::<u64>()
        };
        return Ok(
            json!({"view":{"portVote":{"side":side,"expiry":expiry,"cost":region.cost(Project::Port),
            "capacity":region.capacity(),"delivered":[sent(&rows),sent(&held)],
            "withoutPort":if side==1{Some(Summary::from_rows(&held))}else{None}}}}),
        );
    }
    let pair = [view::resolve(renew, None)?, view::resolve(lapse, None)?];
    let year = Summary::from_rows(&pair[1].rows)
        .first_gap
        .ok_or(Error::Balance("missing port exercise gap"))?;
    let i = (year - 2025) as usize;
    let [a, b] = pair.each_ref().map(|v| v.rows[i].transfer.food);
    let check = answer.map(|ans| {
        json!({
            "year":ans.year==year,
            "highlands":Some(ans.highlands)==a[2][1].checked_sub(b[2][1]),
            "delta":Some(ans.delta)==b[0][1].checked_sub(a[0][1])
        })
    });
    let mut result = compare(pair, side, Comparison::Harbor)?;
    result["view"]["comparison"]["check"] = json!(check);
    Ok(result)
}
