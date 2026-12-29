//! Test choices under common weather. Only the diagnostic upper bound can see
//! other outcomes on a seed. Every playable rule sees its own opening state.
use crate::{
    Error, Result,
    climate::Pathway,
    futures::renewal,
    world::{
        Campaign, Plan, Project, World,
        report::{self, Summary},
    },
};
use serde::Serialize;
use serde_json::{Value, json};

#[derive(Default, Debug, PartialEq, Eq, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
struct Outcome {
    food: u64,
    power: u64,
    habitat: u64,
    carbon_tc: u64,
    min_support: u64,
    gaps: u32,
    caretakers: u32,
}

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct Aggregate {
    clear: u32,
    amended: u32,
    clear_habitat: u64,
    living_wins: u32,
    transition_wins: u32,
    totals: Outcome,
}

impl Aggregate {
    fn add(&mut self, o: Outcome, amended: bool) {
        self.clear += u32::from(o.gaps == 0);
        self.amended += u32::from(amended);
        if o.gaps == 0 {
            self.clear_habitat += o.habitat;
        }
        let t = &mut self.totals;
        t.food += o.food;
        t.power += o.power;
        t.carbon_tc += o.carbon_tc;
        t.habitat += o.habitat;
        t.min_support += o.min_support;
        t.gaps += o.gaps;
        t.caretakers += o.caretakers;
    }

    fn dominates(&self, b: &Self) -> bool {
        let l = self.totals;
        let r = b.totals;
        self.clear >= b.clear
            && l.food <= r.food
            && l.power <= r.power
            && l.gaps <= r.gaps
            && l.caretakers <= r.caretakers
            && l.habitat >= r.habitat
            && l.carbon_tc <= r.carbon_tc
            && l.min_support >= r.min_support
            && (self.clear > b.clear || l != r)
    }
}

/// A blocked regional proposal becomes a hold. Never retry a seed or
/// charge a failed proposal as a completed project.
fn run(mut c: Campaign, seed: u32) -> Result<(Outcome, bool, Option<u32>)> {
    c.weather_seed = Some(seed);
    let mut state = World::open(c.pathway, c.weather_seed, c.edition)?;
    let mut history = Vec::with_capacity(75);
    let mut amended = false;
    let mut caretakers = 0;
    for plan in &mut c.plans {
        for (project, r) in plan.projects.iter_mut().zip(state.regions()) {
            if !r.allows(*project) {
                *project = Project::Hold;
                amended = true;
            }
        }
        let (next, rows) = state.council(*plan)?;
        for r in next.regions() {
            caretakers += u32::from(r.caretaker());
        }
        state = next;
        history.extend(rows);
    }
    super::futures::routes(&c, &history)?;
    let s = Summary::from_rows(&history);
    let regions = &history
        .last()
        .ok_or(Error::Balance("empty depth trial"))?
        .regions;
    Ok((
        Outcome {
            food: s.food_gap,
            power: s.power_gap,
            carbon_tc: s.emissions_tc,
            caretakers,
            gaps: history
                .iter()
                .filter(|y| y.food_gap() + y.power_gap() > 0)
                .count() as u32,
            habitat: regions.iter().map(|r| r.habitat_score).sum(),
            min_support: regions
                .iter()
                .map(|r| r.support)
                .min()
                .ok_or(Error::Balance("missing region"))?,
        },
        amended,
        s.first_gap,
    ))
}

fn variant(c: &Campaign, f: impl Fn(&mut Plan)) -> Campaign {
    let mut r = c.clone();
    r.plans.iter_mut().for_each(f);
    r
}

fn rules() -> Result<[(&'static str, Campaign); 9]> {
    let [base, wind, port] = renewal::schedules()?;
    Ok([
        ("maintain", base.clone()),
        ("windFirst", wind),
        ("portFirst", port),
        ("demand", report::maintained(Pathway::Rise, false)?),
        ("conserveAlways", variant(&base, |p| p.sufficiency = true)),
        ("conserveNever", variant(&base, |p| p.sufficiency = false)),
        ("noGas", variant(&base, |p| p.energy.gas_limit = 0)),
        ("noSharing", variant(&base, |p| p.trade = false)),
        (
            "noWorks",
            variant(&base, |p| p.projects = [Project::Hold; 3]),
        ),
    ])
}

const CHANGES: [&str; 8] = [
    "holdDelta",
    "holdBasin",
    "holdHighlands",
    "toggleSharing",
    "toggleConservation",
    "noGas",
    "noRecycling",
    "noHydroInvestment",
];

fn sensitivity(base: &Campaign, reference: &[Outcome]) -> Result<Vec<Value>> {
    let mut councils = Vec::new();
    for term in 0..base.plans.len() {
        let mut changes = Vec::new();
        for (i, name) in CHANGES.iter().enumerate() {
            let mut probe = base.clone();
            let p = &mut probe.plans[term];
            match i {
                0..3 => p.projects[i] = Project::Hold,
                3 => p.trade = !p.trade,
                4 => p.sufficiency = !p.sufficiency,
                5 => p.energy.gas_limit = 0,
                6 => p.energy.recycle_pct = 0,
                _ => p.energy.hydro_pct = 0,
            }
            if *p == base.plans[term] {
                return Err(Error::Balance("unchanged depth probe"));
            }
            let mut changed = 0;
            let mut lost = 0;
            let mut saved = 0;
            for (seed, before) in reference.iter().enumerate() {
                let (after, _, _) = run(probe.clone(), seed as u32)?;
                changed += u32::from(after != *before);
                lost += u32::from(before.gaps == 0 && after.gaps > 0);
                saved += u32::from(before.gaps > 0 && after.gaps == 0);
            }
            changes.push(json!({"change":name,"changed":changed,"lost":lost,"saved":saved}));
        }
        councils.push(
            json!({"year":2025+term*5,"projects":base.plans[term].projects,"changes":changes}),
        );
    }
    Ok(councils)
}

pub fn study(count: u32) -> Result<Value> {
    if !(1..=4096).contains(&count) {
        return Err(Error::Invalid("Choose 1 to 4096 weather seeds"));
    }
    let rules = rules()?;
    let mut scores = rules.each_ref().map(|_| Aggregate::default());
    let mut reference = Vec::new();
    let mut oracle = 0;
    let mut hindsight_habitat = 0;
    let mut viable_transition = 0;
    let mut recovery = [0u32; 4];
    let mut before_service = 0;
    let mut witnesses = [None; 4];
    for seed in 0..count {
        let mut outcomes = rules.each_ref().map(|_| Outcome::default());
        let mut best_habitat = None;
        let mut wind_gap = None;
        for (i, (_, campaign)) in rules.iter().enumerate() {
            let (o, amended, first) = run(campaign.clone(), seed)?;
            if i == 0 && seed < 32 {
                reference.push(o);
            }
            if i == 1 {
                wind_gap = first;
            }
            scores[i].add(o, amended);
            outcomes[i] = o;
            if o.gaps == 0 {
                best_habitat = Some(o.habitat.max(best_habitat.unwrap_or(0)));
            }
        }
        // Equal outcomes share credit. The support floor is the existing
        // threshold for a region to retain normal construction capacity.
        let carbon = outcomes
            .iter()
            .filter(|o| o.gaps == 0 && o.min_support >= 40)
            .map(|o| o.carbon_tc)
            .min();
        viable_transition += u32::from(carbon.is_some());
        for (score, o) in scores.iter_mut().zip(outcomes) {
            if o.gaps == 0 {
                score.living_wins += u32::from(Some(o.habitat) == best_habitat);
                score.transition_wins +=
                    u32::from(o.min_support >= 40 && Some(o.carbon_tc) == carbon);
            }
        }
        oracle += u32::from(best_habitat.is_some());
        hindsight_habitat += best_habitat.unwrap_or(0);
        let group = usize::from(outcomes[1].gaps == 0) * 2 + usize::from(outcomes[2].gaps == 0);
        recovery[group] += 1;
        witnesses[group].get_or_insert(seed);
        if group == 0 && wind_gap.is_some_and(|y| y < 2076) {
            before_service += 1;
        }
    }
    let councils = sensitivity(&rules[0].1, &reference)?;
    let best = scores
        .iter()
        .map(|s| s.clear)
        .max()
        .ok_or(Error::Balance("no depth rules"))?;
    let mut table = vec![];
    for (i, (name, _)) in rules.iter().enumerate() {
        let better: Vec<_> = scores
            .iter()
            .enumerate()
            .filter(|(_, s)| s.dominates(&scores[i]))
            .map(|(j, _)| rules[j].0)
            .collect();
        table.push(json!({"name":name,"record":scores[i],"dominatedBy":better}));
    }
    Ok(json!({
        "observations":[{"seeds":count,"rules":rules.len(),"changes":councils.len()*CHANGES.len(),
            "probeSeeds":reference.len(),"best":best,"oracle":oracle,
            "neither":recovery[0],"portOnly":recovery[1],"windOnly":recovery[2],"both":recovery[3],
            "beforeService":before_service,"viableTransition":viable_transition}],
        "exampleSeeds":{"neither":witnesses[0],"portOnly":witnesses[1],"windOnly":witnesses[2],"both":witnesses[3]},
        "hindsightHabitatOnClearSeeds":hindsight_habitat,"policies":table,"councils":councils
    }))
}
