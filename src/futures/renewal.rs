//! A complete journal on each side keeps later investments in the experiment.
use super::{Comparison, compare};
use crate::{
    Error, Result,
    climate::Pathway,
    world::{self, Campaign, Project, report, view},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub(crate) const BASIN: usize = 1;
pub(crate) const DECISION: usize = 6;
pub(crate) const EARLY: usize = 10;
pub(crate) const LATE: usize = 11;

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    Brief,
    Decision,
    Review,
}

pub(crate) fn schedules() -> Result<[Campaign; 3]> {
    let renew = report::maintained(Pathway::Rise, true)?;
    let mut restore = renew.clone();
    restore.plans[DECISION].projects[BASIN] = Project::Restore;
    let mut reschedule = restore.clone();
    reschedule.plans[EARLY].projects[BASIN] = Project::Port;
    reschedule.plans[LATE].projects[BASIN] = Project::Wind;
    Ok([renew, restore, reschedule])
}

pub(crate) fn opening(c: &Campaign) -> Result<(world::Region, u32)> {
    let mut prefix = c.clone();
    prefix.plans.truncate(DECISION);
    let (state, _) = world::replay(&prefix)?;
    let basin = state.regions()[BASIN];
    let expiry = basin
        .expiries(state.year())
        .into_iter()
        .find_map(|(p, y)| (p == Project::Port).then_some(y))
        .ok_or(Error::Balance("missing Basin port"))?;
    Ok((basin, expiry))
}

pub(super) fn study(edition: world::Edition, phase: Phase, side: usize) -> Result<Value> {
    let [renew, restore, advance] = schedules()?.map(|c| Campaign { edition, ..c });
    let (campaigns, titles) = match phase {
        Phase::Brief => {
            if side != 0 {
                return Err(Error::Invalid(
                    "Choose a project before selecting a history",
                ));
            }
            let (r, expiry) = opening(&renew)?;
            if !r.allows(Project::Port) || !r.allows(Project::Restore) {
                return Err(Error::Balance("the Basin needs two legal choices"));
            }
            return Ok(json!({"view":{"renewal":{
                "phase":phase,"capacity":r.capacity(),"expiry":expiry,
                "renewCost":r.cost(Project::Port),"restoreCost":r.cost(Project::Restore)
            }}}));
        }
        Phase::Decision => ([renew, restore], ["Renew port", "Restore field"]),
        Phase::Review => ([restore, advance], ["Wind first", "Port first"]),
    };
    let [left, right] = campaigns;
    let pair = [view::resolve(left, None)?, view::resolve(right, None)?];
    let habitat = pair.each_ref().map(|f| {
        f.rows[74]
            .regions
            .iter()
            .map(|r| r.habitat_score)
            .sum::<u64>()
    });
    let mut result = compare(pair, side, Comparison::Renewal(titles))?;
    result["view"]["renewal"] = json!({"phase":phase,"habitat":habitat});
    Ok(result)
}
