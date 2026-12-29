//! An adoption is a proposed atomic replacement of the journal. Only a
//! successful storage completion can publish that replacement to the caller.
use crate::{Error, Result, climate::Scenario, delta::*};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

fn digest(data: &impl Serialize) -> Result<String> {
    Ok(hex::encode(Sha256::digest(serde_json::to_vec(data)?)))
}
// A digest of the edition inputs, independent of the host and build paths.
fn content() -> String {
    static CONTENT: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
        let mut hash = Sha256::new();
        for file in [
            include_str!("../knowledge/delta.md"),
            include_str!("../knowledge/climate.md"),
            &crate::v1_text(include_str!("../RULES.md")),
        ] {
            hash.update(file.as_bytes());
            hash.update([0]);
        }
        hex::encode(hash.finalize())
    });
    CONTENT.clone()
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Ticket {
    pub id: u32,
    pub parent: String,
    pub revision: u32,
    pub plan: Plan,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Save {
    engine: String,
    rules: u32,
    content: String,
    scenario: Scenario,
    sequence: u32,
    history: Vec<Ticket>,
}
impl Save {
    fn new(scenario: Scenario, sequence: u32) -> Result<Self> {
        scenario.validate()?;
        Ok(Self {
            engine: env!("CARGO_PKG_VERSION").into(),
            rules: if scenario == Scenario::default() {
                1
            } else {
                2
            },
            content: content(),
            scenario,
            sequence,
            history: Vec::new(),
        })
    }
    fn parent(&self, n: usize) -> Result<String> {
        digest(&(
            &self.engine,
            self.rules,
            &self.content,
            self.scenario,
            &self.history[..n],
        ))
    }
    fn check(&self) -> Result<()> {
        let expected = Self::new(self.scenario, self.sequence)?;
        if self.engine != expected.engine
            || self.rules != expected.rules
            || self.content != expected.content
            || self.history.len() > 15
        {
            return Err(Error::Version);
        }
        let mut previous = 0;
        for (i, t) in self.history.iter().enumerate() {
            if t.id <= previous || t.id > self.sequence || t.parent != self.parent(i)? {
                return Err(Error::Version);
            }
            previous = t.id;
        }
        self.current()?;
        Ok(())
    }
    pub fn current(&self) -> Result<State> {
        self.history
            .iter()
            .try_fold(State::opening(self.scenario)?, |s, t| {
                Ok(s.plan(&t.plan)?.end)
            })
    }
    fn next_id(&self) -> Result<u32> {
        self.sequence
            .checked_add(1)
            .ok_or(Error::Invalid("Decision limit reached"))
    }
    pub fn count(&self) -> usize {
        self.history.len()
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Session {
    pub save: Save,
    draft: Plan,
    revision: u32,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "camelCase", deny_unknown_fields)]
pub enum Event {
    Toggle { project: Project },
    Policy { policy: Policy },
    Adopt { ticket: Ticket },
    Undo,
    Restart { scenario: Scenario },
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Write {
    pub next: Session,
    pub retry: Option<Ticket>,
}
impl Write {
    pub fn bytes(&self) -> Result<String> {
        Ok(serde_json::to_string(&self.next.save)?)
    }
    pub fn finish(self, committed: bool) -> Result<Session> {
        if !committed {
            return Err(Error::Invalid(
                "Save failed. The previous plan is still active.",
            ));
        }
        Ok(self.next)
    }
}
pub enum Transition {
    Ready(Session),
    Store(Write),
}
impl Session {
    pub fn load(raw: Option<&str>) -> Result<Self> {
        let save = match raw {
            Some(s) if s.len() > 65536 => return Err(Error::Version),
            Some(s) => serde_json::from_str(s)?,
            None => Save::new(Scenario::default(), 0)?,
        };
        save.check()?;
        let draft = save.current()?.unchanged();
        Ok(Self {
            save,
            draft,
            revision: 0,
        })
    }
    /// Recover only from a freshly loaded journal. The interrupted request
    /// contains the exact draft, even if the player edited it multiple times.
    pub fn resume(mut self, ticket: &Ticket) -> Result<Self> {
        if self.revision != 0 || self.draft != self.save.current()?.unchanged() {
            return Err(Error::Stale);
        }
        if ticket.id == self.save.next_id()? {
            if ticket.parent != self.save.parent(self.save.count())? {
                return Err(Error::Stale);
            }
            self.draft = ticket.plan.clone();
            self.revision = ticket.revision;
        }
        Ok(self)
    }
    pub fn validate(&self) -> Result<()> {
        self.save.check()?;
        let s = self.save.current()?;
        if !s.done() {
            s.plan(&self.draft)?;
        }
        Ok(())
    }
    pub fn ticket(&self) -> Result<Ticket> {
        Ok(Ticket {
            id: self.save.next_id()?,
            parent: self.save.parent(self.save.count())?,
            revision: self.revision,
            plan: self.draft.clone(),
        })
    }
    pub fn step(&self, event: Event) -> Result<Transition> {
        let mut next = self.clone();
        let inherited = self.save.current()?;
        let mut retry = None;
        match event {
            Event::Adopt { ticket } => {
                if let Some(old) = self.save.history.iter().find(|t| t.id == ticket.id) {
                    return if old == &ticket {
                        Ok(Transition::Ready(self.clone()))
                    } else {
                        Err(Error::Conflict)
                    };
                }
                if self.ticket()? != ticket {
                    return Err(Error::Stale);
                }
                next.draft = inherited.plan(&ticket.plan)?.end.unchanged();
                next.save.sequence = ticket.id;
                retry = Some(ticket.clone());
                next.save.history.push(ticket);
            }
            Event::Restart { scenario } => {
                next.save = Save::new(scenario, self.save.next_id()?)?;
                next.draft = Plan::default();
            }
            Event::Undo => {
                next.draft = next
                    .save
                    .history
                    .pop()
                    .ok_or(Error::Invalid("No adopted plan"))?
                    .plan;
                next.save.sequence = self.save.next_id()?;
            }
            event @ (Event::Toggle { .. } | Event::Policy { .. }) => {
                match event {
                    Event::Toggle { project } => {
                        if next.draft.projects.contains(&project) {
                            next.draft.projects.retain(|p| *p != project);
                        } else {
                            next.draft.projects.push(project);
                            next.draft.projects.sort();
                        }
                    }
                    Event::Policy { policy } => next.draft.policy = policy,
                    _ => return Err(Error::Invalid("Unknown preview")),
                }
                inherited.plan(&next.draft)?;
                next.revision = self
                    .revision
                    .checked_add(1)
                    .ok_or(Error::Invalid("Revision limit reached"))?;
                return Ok(Transition::Ready(next));
            }
        }
        next.revision = 0;
        Ok(Transition::Store(Write { next, retry }))
    }

    pub fn view(&self) -> Result<Value> {
        let scenario = self.save.scenario;
        let mut current = State::opening(scenario)?;
        let mut archive = Vec::new();
        let mut last = None;
        for t in &self.save.history {
            let run = current.plan(&t.plan)?;
            archive.push(json!({"year":current.year,"projects":label(&t.plan.projects),"policy":t.plan.policy,
                "food":run.end.food_gap-current.food_gap,"power":run.end.power_gap-current.power_gap,
                "support":run.end.support,"votes":run.end.votes(),"years":run.years}));
            let end = run.end.clone();
            last = Some((current, run));
            current = end;
        }
        let done = current.done();
        let (start, run) = if done {
            last.ok_or(Error::Balance("empty history"))?
        } else {
            (current.clone(), current.plan(&self.draft)?)
        };
        let end = &run.end;
        let baseline = start.plan(&start.unchanged())?.end;
        let (legal, opened, closed) = end.options(&baseline);
        let mut future = end.clone();
        while !future.done() {
            future = future.plan(&future.unchanged())?.end;
        }
        let cards=PROJECTS.map(|p|{
            let yes=self.draft.projects.contains(&p);
            let mut ids=self.draft.projects.clone();
            if !yes{ids.push(p);}
            let cost=current.cost(&ids);
            let (votes,metal)=p.price();
            let detail=match p{
                Project::Wind=>"Supply 4 power per year for 20 years. Retirement returns a plot and 3 scrap.",
                Project::Restore=>"Give up one field now. After five years, the marsh supports fisheries and water retention.",
                Project::Cultivate if current.land.open==0=>"Convert one mature marsh into cropland.",
                Project::Cultivate=>"Use an open plot for a field. Each working field grows 3 food.",
                Project::Irrigate=>"Irrigate up to two extra fields when water is available. Permanent.",
                Project::Homes=>"Reduce annual household electricity needs by 2. Permanent.",
                Project::Recover=>"Reduce annual food needs by 3 through lower waste. Permanent.",
            };
            json!({"id":p,"name":p.name(),"yes":yes,"reason":cost.reasons.first(),"votes":votes,"metal":metal,"detail":detail})
        });
        let first = run.years.iter().find(|y| y.food_gap + y.power_gap > 0);
        let highlighted = first
            .or_else(|| run.years.first())
            .ok_or(Error::Balance("missing year"))?;
        let retired = run
            .years
            .iter()
            .filter(|y| y.retired > 0)
            .map(|y| y.year + 1)
            .collect::<Vec<_>>();
        let mut warning = match first {
            Some(y) => {
                let mut gaps = Vec::new();
                if y.food_gap > 0 {
                    gaps.push(format!("{} food", y.food_gap));
                }
                if y.power_gap > 0 {
                    gaps.push(format!("{} household power", y.power_gap));
                }
                format!(
                    "{} · The first shortage is {}. The limiting factor is {}.",
                    y.year,
                    gaps.join(" and "),
                    y.constraint().to_lowercase()
                )
            }
            None => "Food and household power needs are covered for five years.".into(),
        };
        for date in retired {
            warning.push_str(&format!(
                " A turbine retires as {date} begins, releasing 3 scrap."
            ));
        }
        if !end.done() {
            warning.push_str(&format!(" The next council gets {} votes.", end.votes()));
        }
        let clock = (2025..=scenario.horizon).step_by(5).collect::<Vec<_>>();
        let ticket = if done { None } else { Some(self.ticket()?) };
        Ok(json!({
            "scenario":scenario,"clock":clock,"turn":self.save.count()+1,"total":clock.len()-1,
            "done":done,"ticket":ticket,"draft":self.draft,"revision":self.revision,
            "cards":cards,"archive":archive,"start":start,"end":end,"future":future,
            "votes":start.votes(),"left":start.votes()-run.cost.votes,"metalLeft":start.metal-run.cost.metal,
            "food":end.food_gap-start.food_gap,"power":end.power_gap-start.power_gap,
            "burned":end.carbon-start.carbon,"pressure":end.pressure(),
            "years":run.years,"highlight":highlighted,"warning":warning,"opened":opened,"closed":closed,
            "options":legal.len(),"showOptions":!end.done(),"haze":end.pressure().min(2),
            "crop":3*highlighted.farms,"fish":highlighted.harvest-3*highlighted.farms,
        }))
    }
}
