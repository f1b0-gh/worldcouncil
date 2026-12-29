//! Fixed policy comparisons. Each path is a normal legal command history.
use super::{Campaign, Plan, Project, Year, replay};
use crate::{Result, climate::Pathway};
use serde::Serialize;

pub fn strategy(pathway: Pathway, kind: u8) -> Campaign {
    let mut plans = vec![Plan::default(); 15];
    if kind > 0 {
        for p in &mut plans {
            p.trade = true;
            p.sufficiency = kind == 1;
            p.energy.recycle_pct = 65;
            p.energy.hydro_pct = 80;
        }
        let sequence = if kind == 1 {
            [
                Project::Canals,
                Project::Seeds,
                Project::Retrofit,
                Project::Wind,
                Project::Granary,
                Project::Port,
            ]
        } else {
            [
                Project::Seeds,
                Project::Canals,
                Project::Wind,
                Project::Granary,
                Project::Port,
                Project::Retrofit,
            ]
        };
        for (p, project) in plans.iter_mut().zip(sequence) {
            p.projects = [project; 3];
        }
    }
    Campaign {
        pathway,
        plans,
        weather_seed: None,
    }
}

#[derive(Default, Serialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub food_gap: u64,
    pub power_gap: u64,
    pub food_sent: u64,
    pub power_sent: u64,
    pub first_gap: Option<u32>,
    pub emissions_tc: u64,
}

impl Summary {
    pub fn from_rows(rows: &[Year]) -> Self {
        let mut s = Self::default();
        for r in rows {
            s.food_gap += r.food_gap();
            s.power_gap += r.power_gap();
            s.food_sent += r.transfer.food.iter().flatten().sum::<u64>();
            s.power_sent += r.transfer.power.iter().flatten().sum::<u64>();
            s.emissions_tc += r.emissions();
            if r.food_gap() + r.power_gap() > 0 {
                s.first_gap.get_or_insert(r.weather.year);
            }
        }
        s
    }
}

pub fn compare() -> Result<Vec<serde_json::Value>> {
    let mut results = Vec::new();
    for pathway in [Pathway::Decline, Pathway::Steady, Pathway::Rise] {
        for kind in 0..3 {
            let (_, rows) = replay(&strategy(pathway, kind))?;
            let inspect = |i: usize| {
                let r = &rows[i];
                serde_json::json!({"year":r.weather.year,"heat":r.weather.opening_pressure,"ppm":r.weather.climate.milli_ppm,
                    "temperature":r.weather.climate.surface,"emissionsTc":r.emissions(),"people":r.population(),
                    "food":r.food_gap(),"power":r.power_gap(),"shipped":r.transfer.food.iter().flatten().sum::<u64>(),
                    "regions":r.regions.map(|a|[a.harvest,a.food_need,a.home_need,a.power_gap,a.habitat_score])})
            };
            results.push(serde_json::json!({"pathway":pathway,"kind":kind,"summary":Summary::from_rows(&rows),
                "opening":inspect(0),"drought":inspect(73),"last":inspect(74)}));
        }
    }
    Ok(results)
}
