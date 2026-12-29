//! One JSON request per line on native and WASI. No stock, temperature,
//! account or vote can be supplied as an input to a game.
use crate::{
    Error, Result,
    climate::{self, Emissions, Scenario},
    delta::{self, Plan, Project, State},
    ecodyco, heatwave,
    session::{Event, Session, Transition, Write},
    world,
};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum Request {
    Open {
        save: Option<String>,
        retry: Option<String>,
    },
    Delta {
        state: String,
        event: Event,
    },
    Finish {
        pending: String,
        committed: bool,
    },
    Valley {
        seed: u32,
    },
    Heat {
        state: String,
        event: heatwave::Event,
    },
    Opening {
        projects: Vec<Project>,
    },
    Trace {
        #[serde(default)]
        scenario: Scenario,
        commands: Vec<Plan>,
    },
    HeatTrace {
        seed: u32,
        commands: Vec<heatwave::Action>,
    },
    ClimateTrace {
        emissions: Vec<Emissions>,
    },
    Ecodyco {
        experiment: ecodyco::Experiment,
    },
    Explore {
        task: Box<crate::futures::Task>,
    },
    World {
        #[serde(default = "world::Campaign::current")]
        campaign: world::Campaign,
        action: Option<world::view::Action>,
    },
}
fn show(s: Session) -> Result<Value> {
    Ok(json!({"state":serde_json::to_string(&s)?,"view":s.view()?}))
}
fn valley(s: heatwave::Valley) -> Result<Value> {
    Ok(json!({"state":serde_json::to_string(&s)?,"view":s.view()?}))
}
fn delivery(transition: Transition) -> Result<Value> {
    match transition {
        Transition::Ready(s) => show(s),
        Transition::Store(write) => {
            let retry = write
                .retry
                .as_ref()
                .map(serde_json::to_string)
                .transpose()?;
            Ok(
                json!({"write":write.bytes()?,"retry":retry,"pending":serde_json::to_string(&write)?}),
            )
        }
    }
}
pub fn handle(request: Request) -> Result<Value> {
    match request {
        Request::Explore { task } => crate::futures::explore(*task),
        Request::World { campaign, action } => world::view::view(campaign, action),
        Request::ClimateTrace { emissions } => Ok(json!({"years":climate::replay(&emissions)?})),
        Request::Ecodyco { experiment } => {
            let years = ecodyco::replay(&experiment)?;
            Ok(json!({"view":{"edition":"basin-v1","experiment":experiment,"years":years}}))
        }
        Request::Open { save, retry } => {
            let session = Session::load(save.as_deref())?;
            if let Some(raw) = retry {
                let ticket = serde_json::from_str(&raw)?;
                let resumed = session.resume(&ticket)?;
                delivery(resumed.step(Event::Adopt { ticket })?)
            } else {
                show(session)
            }
        }
        Request::Delta { state, event } => {
            let session: Session = serde_json::from_str(&state)?;
            session.validate()?;
            delivery(session.step(event)?)
        }
        Request::Finish { pending, committed } => {
            let write: Write = serde_json::from_str(&pending)?;
            let session = write.finish(committed)?;
            session.validate()?;
            show(session)
        }
        Request::Valley { seed } => valley(heatwave::Valley::new(seed)),
        Request::Heat { state, event } => {
            let mut s: heatwave::Valley = serde_json::from_str(&state)?;
            s.step(event)?;
            valley(s)
        }
        Request::Opening { projects } => {
            let mut value =
                serde_json::to_value(State::opening(Scenario::default())?.cost(&projects))?;
            value["projects"] = json!(projects);
            Ok(value)
        }
        Request::Trace { scenario, commands } => {
            let mut history = delta::replay(scenario, &commands)?;
            let run = history.pop().ok_or(Error::Invalid("Empty trace"))?;
            let mut value = serde_json::to_value(&run)?;
            value["commands"] = json!(commands);
            value["legal"] = json!(run.end.legal());
            Ok(value)
        }
        Request::HeatTrace { seed, commands } => {
            let (s, _) = heatwave::replay(seed, &commands)?;
            Ok(
                json!({"seed":seed,"commands":commands,"view":s,"resources":s.resources()?,"coverage":s.coverage()}),
            )
        }
    }
}
pub fn answer(line: &[u8]) -> Value {
    let result = serde_json::from_slice(line)
        .map_err(Error::from)
        .and_then(handle);
    match result {
        Ok(v) => v,
        Err(e) => json!({"error":e.to_string()}),
    }
}
