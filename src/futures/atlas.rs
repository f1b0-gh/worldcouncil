//! Public strategies are chosen before the trial. The trial supplies weather.
use crate::{
    Error, Result,
    climate::Pathway,
    world::{Campaign, Project, Year, replay, report},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Strategy {
    Technology,
    Sufficiency,
    Conservation,
}
pub const STRATEGIES: [Strategy; 3] = [
    Strategy::Technology,
    Strategy::Sufficiency,
    Strategy::Conservation,
];

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Priority {
    Food,
    Habitat,
    Carbon,
    Power,
}

pub fn schedule(pathway: Pathway, seed: u32, strategy: Strategy) -> Campaign {
    let mut c = report::strategy(
        pathway,
        if strategy == Strategy::Technology {
            2
        } else {
            1
        },
    );
    if strategy == Strategy::Conservation {
        c.plans[6].projects = [Project::Restore; 3];
        c.plans[7].projects = [Project::Restore; 3];
    }
    c.weather_seed = Some(seed);
    c
}

#[derive(Default, Serialize, Clone, Copy, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Score {
    pub food: u64,
    pub habitat: u64,
    pub carbon: u64,
    pub power: u64,
}
impl Score {
    pub fn from_rows(rows: &[Year]) -> Result<Self> {
        let last = rows.last().ok_or(Error::Balance("empty atlas history"))?;
        let summary = report::Summary::from_rows(rows);
        Ok(Self {
            food: summary.food_gap,
            habitat: last.regions.iter().map(|r| r.habitat_score).sum(),
            carbon: summary.emissions_tc,
            power: summary.power_gap,
        })
    }
    fn value(self, p: Priority) -> u64 {
        match p {
            Priority::Food => self.food,
            Priority::Carbon => self.carbon,
            Priority::Power => self.power,
            Priority::Habitat => self.habitat,
        }
    }
    fn penalty(self, p: Priority) -> u64 {
        if p == Priority::Habitat {
            300 - self.habitat
        } else {
            self.value(p)
        }
    }
}

pub fn trial(pathway: Pathway, seed: u32, strategy: Strategy) -> Result<Option<Score>> {
    match replay(&schedule(pathway, seed, strategy)) {
        Ok((_, rows)) => Score::from_rows(&rows).map(Some),
        Err(Error::Refused(_)) => Ok(None),
        Err(err) => Err(err),
    }
}

#[derive(Serialize, Clone, Copy)]
struct Counterexample {
    seed: u32,
    metric: Priority,
    primary: bool,
    alternative: Strategy,
    value: u64,
    better: u64,
}

pub fn advice(pathway: Pathway, priority: Priority, count: u32) -> Result<Value> {
    if !(1..=65536).contains(&count) {
        return Err(Error::Invalid("Choose 1 to 65536 weather trials"));
    }
    let mut reports = Vec::new();
    let mut totals = [Score::default(); 3];
    let mut gaps = [0; 3];
    let mut extremes = [(u64::MAX, 0); 3];
    let mut losses: [Option<Counterexample>; 3] = [None; 3];
    let mut invalid = [0; 3];
    let mut paired = 0u64;
    let mut worst_seed = [0; 3];
    for seed in 0..count {
        let mut scores = [Score::default(); 3];
        let mut feasible = true;
        for (i, strategy) in STRATEGIES.into_iter().enumerate() {
            if let Some(score) = trial(pathway, seed, strategy)? {
                scores[i] = score;
            } else {
                invalid[i] += 1;
                feasible = false;
            }
        }
        if !feasible {
            continue;
        }
        paired += 1;
        for (i, score) in scores.iter().copied().enumerate() {
            let t = &mut totals[i];
            t.food += score.food;
            t.power += score.power;
            t.carbon += score.carbon;
            t.habitat += score.habitat;
            gaps[i] += u32::from(score.food + score.power > 0);
            let value = score.value(priority);
            let (low, high) = extremes[i];
            if paired == 1
                || (if priority == Priority::Habitat {
                    value < low
                } else {
                    value > high
                })
            {
                worst_seed[i] = seed;
            }
            extremes[i] = (low.min(value), high.max(value));
            for metric in [
                priority,
                Priority::Food,
                Priority::Habitat,
                Priority::Carbon,
                Priority::Power,
            ] {
                if losses[i]
                    .as_ref()
                    .is_some_and(|v| v.primary || metric != priority)
                {
                    continue;
                }
                if let Some((j, other)) = scores
                    .iter()
                    .enumerate()
                    .find(|(_, s)| s.penalty(metric) < score.penalty(metric))
                {
                    losses[i] = Some(Counterexample {
                        seed,
                        metric,
                        primary: metric == priority,
                        alternative: STRATEGIES[j],
                        value: score.value(metric),
                        better: other.value(metric),
                    });
                    break;
                }
            }
        }
    }
    if paired == 0 {
        return Err(Error::Refused(
            "No trials with three feasible strategies".into(),
        ));
    }
    let mut order = [0, 1, 2];
    let penalty = |i: usize| {
        if priority == Priority::Habitat {
            300 * paired - totals[i].habitat
        } else {
            totals[i].value(priority)
        }
    };
    order.sort_by_key(|&i| penalty(i));
    for i in order {
        let t = totals[i];
        reports.push(json!({"strategy":STRATEGIES[i],"infeasible":invalid[i],"gapTrials":gaps[i],
            "total":t,"mean":{"foodMilliKt":t.food*1000/paired,"habitat":t.habitat/paired,
                "powerMwh":t.power*1000/paired,"carbon":t.carbon/paired},
            "range":extremes[i],"counterexample":losses[i],"worstSeed":worst_seed[i],"best":penalty(i)==penalty(order[0])}));
    }
    Ok(
        json!({"pathway":pathway,"priority":priority,"trials":count,"paired":paired,"strategies":reports}),
    )
}
