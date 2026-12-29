//! The buyer sees only the journal prefix. The seed belongs to the host and
//! the inspection result enters the public view only when the receipt arrives.
use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    Water,
    Cold,
    Inspect,
    Backup,
    Save,
    Send,
    Lose,
    Withdraw,
    Recover,
    Stop,
    Both,
    One,
}
use Action::*;
impl Action {
    fn name(self) -> &'static str {
        match self {
            Water => "Waterworks first",
            Cold => "Cold store first",
            Inspect => "Inspect the spare reels",
            Backup => "Hire a generator",
            Save => "Keep the reserve",
            Send => "Send the order",
            Lose => "Send and lose the reply",
            Withdraw => "Withdraw before sending",
            Recover => "Recover the receipt",
            Stop => "Withdraw after sending",
            Both => "Build both lines",
            One => "Build the priority line",
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    Priority,
    Mandate,
    Dispatch,
    Uncertain,
    Stopped,
    Sign,
    End,
}
use Phase::*;
impl Phase {
    pub fn choices(self) -> &'static [Action] {
        match self {
            Priority => &[Water, Cold],
            Mandate => &[Inspect, Backup, Save],
            Dispatch => &[Send, Lose, Withdraw],
            Uncertain => &[Recover, Stop],
            Stopped => &[Recover],
            Sign => &[Both, One],
            End => &[],
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct View {
    pub phase: Phase,
    pub first: Option<Action>,
    pub order: Option<Action>,
    pub finding: Option<&'static str>,
    pub generator: bool,
    pub withdrawn: bool,
    pub pending: u32,
    pub paid: u32,
    pub lines: Vec<Action>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Account {
    pub free: u32,
    pub held: u32,
    pub used: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quarantined: Option<u32>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Resources {
    pub money: Account,
    pub copper: Account,
    pub crews: Account,
    pub carbon: Account,
}
impl View {
    fn other(&self) -> Action {
        if self.first == Some(Water) {
            Cold
        } else {
            Water
        }
    }
    pub fn resources(&self) -> Result<Resources> {
        let built = self.phase == End;
        let mut cost = 0;
        let mut emissions = 0;
        for site in &self.lines {
            let (price, carbon) = match site {
                Water => (50000, 20),
                Cold => (45000, 25),
                _ => return Err(Error::Balance("site")),
            };
            cost += price;
            emissions += carbon;
        }
        let count = self.lines.len() as u32;
        let quarantine = if self.finding == Some("pass") { 0 } else { 2 };
        let row = |total: u32,
                   claimed: u32,
                   spent: u32,
                   held: u32,
                   quarantined: Option<u32>|
         -> Result<Account> {
            let free = total
                .checked_sub(claimed + spent + held + quarantined.unwrap_or_default())
                .ok_or(Error::Balance("heatwave"))?;
            Ok(Account {
                free,
                held: held + if built { 0 } else { claimed },
                used: spent + if built { claimed } else { 0 },
                quarantined,
            })
        };
        Ok(Resources {
            money: row(100000, cost, self.paid, self.pending, None)?,
            copper: row(12, 6 * count, 0, 0, Some(quarantine))?,
            crews: row(2, if built { 0 } else { count }, 0, 0, None)?,
            carbon: row(50, emissions, 0, 0, None)?,
        })
    }
    pub fn coverage(&self) -> [&'static str; 2] {
        [Water, Cold].map(|site| {
            if self.lines.contains(&site) {
                if self.phase == End {
                    "Permanent"
                } else {
                    "Reserved"
                }
            } else if self.generator {
                "48 h backup"
            } else if self.phase == End {
                "Unprotected"
            } else {
                "Awaiting line"
            }
        })
    }
    fn settle(&mut self, seed: u32) -> Result<&'static str> {
        if self.pending != 5000 || self.paid != 0 {
            return Err(Error::Balance("receipt"));
        }
        self.paid = self.pending;
        self.pending = 0;
        self.phase = Sign;
        Ok(match self.order {
            Some(Inspect) if seed & 1 == 1 => {
                self.finding = Some("pass");
                "Receipt E1 confirms €5,000. The inspector certified both reels. Six are now free."
            }
            Some(Inspect) => {
                self.finding = Some("fail");
                "Receipt E1 confirms €5,000. Both reels failed inspection and stay in quarantine."
            }
            Some(Backup) => {
                self.generator = true;
                "Receipt E1 confirms €5,000. The other site has 48 hours of backup."
            }
            _ => return Err(Error::Balance("missing order")),
        })
    }
    fn apply(&mut self, seed: u32, action: Action) -> Result<&'static str> {
        if !self.phase.choices().contains(&action) {
            return Err(Error::Invalid("Illegal order at this stage"));
        }
        let note = match action {
            Water | Cold => {
                self.first = Some(action);
                self.lines.push(action);
                self.phase = Mandate;
                "Six reels and one crew are reserved. Four certified reels remain. The other site needs six."
            }
            Inspect | Backup => {
                self.order = Some(action);
                self.pending = 5000;
                self.phase = Dispatch;
                "The buyer can place one €5,000 order. Nothing has been sent."
            }
            Save => {
                self.phase = Sign;
                "The emergency window closed without an order. The council retained its funds."
            }
            Withdraw => {
                self.withdrawn = true;
                self.pending = 0;
                self.phase = Sign;
                "The order never left the buyer. All €5,000 are free again."
            }
            Lose => {
                self.phase = Uncertain;
                "No reply arrived for E1. The buyer keeps €5,000 on hold. The result is unknown."
            }
            Stop => {
                self.withdrawn = true;
                self.phase = Stopped;
                "New orders are blocked. E1 was already sent, so the €5,000 hold remains."
            }
            Send | Recover => self.settle(seed)?,
            Both => {
                if self.resources()?.copper.free < 6 {
                    return Err(Error::Invalid("Two more certified reels needed"));
                }
                self.lines.push(self.other());
                self.phase = End;
                "Both lines are complete. All twelve reels are installed."
            }
            One => {
                self.phase = End;
                "The priority line is complete. Its crew returned. Six reels remain in service."
            }
        };
        self.resources()?;
        Ok(note)
    }
    fn choices(&self) -> Result<Vec<Value>> {
        let r = self.resources()?;
        let free = r.money.free;
        let other = if self.other() == Water {
            "waterworks"
        } else {
            "cold store"
        };
        let mut result = vec![];
        for &a in self.phase.choices() {
            let blocked = a == Both && r.copper.free < 6;
            let (tag,detail)=match a {
                Water|Cold=>{
                    let mut preview=self.clone();preview.apply(0,a)?;
                    let after=preview.resources()?;
                    (if a==Water{"€50,000"}else{"€45,000"},format!("Reserve six reels, one crew and {} t CO₂e. That leaves €{} and four certified reels free.",after.carbon.held,after.money.free))
                }
                Inspect=>("€5,000","A passing inspection unlocks two reels. A failed inspection costs the same.".into()),
                Backup=>("€5,000",format!("The {other} gets power for 48 hours. The rental ends after the heatwave.")),
                Save=>("€0",format!("Keep €{free} free. The {other} will have no protection.")),
                Send=>("Normal reply","The contractor will fulfil the selected order and return a receipt.".into()),
                Lose=>("Test a failure","Send the order and lose the reply. You will need to reconcile it.".into()),
                Withdraw=>("Release €5,000","Cancel before dispatch and release the reservation.".into()),
                Stop=>("Keep hold","Block future orders. The sent order still needs a receipt.".into()),
                Recover=>("No new order","Recover the receipt for E1. There is no second charge.".into()),
                One=>("1 line",format!("Finish the reserved line and keep €{free} free.")),
                Both if blocked=>("View shortage",format!("Short by {} reels. Only {} are free. The second line needs six.",6-r.copper.free,r.copper.free)),
                Both=>("2 lines","Use the six remaining reels and the second crew. Both sites will have permanent power.".into()),
            };
            result
                .push(json!({"id":a,"name":a.name(),"tag":tag,"detail":detail,"blocked":blocked}));
        }
        Ok(result)
    }
}

pub fn replay(seed: u32, commands: &[Action]) -> Result<(View, Vec<Value>)> {
    let mut view = View {
        phase: Priority,
        first: None,
        order: None,
        finding: None,
        generator: false,
        withdrawn: false,
        pending: 0,
        paid: 0,
        lines: Vec::new(),
    };
    let mut journal = Vec::new();
    for &a in commands {
        let note = view.apply(seed, a)?;
        journal.push(json!({"name":a.name(),"note":note}));
    }
    Ok((view, journal))
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Valley {
    seed: u32,
    commands: Vec<Action>,
    cut: usize,
    previous: Option<Vec<Action>>,
}
#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", deny_unknown_fields)]
pub enum Event {
    Choose { action: Action },
    Seek { cut: usize },
    Latest,
    Branch,
    Again,
}
impl Valley {
    pub fn new(seed: u32) -> Self {
        Self {
            seed,
            commands: vec![],
            cut: 0,
            previous: None,
        }
    }
    pub fn step(&mut self, event: Event) -> Result<()> {
        let (now, _) = replay(self.seed, &self.commands)?;
        match event {
            Event::Choose { action } => {
                if self.cut != self.commands.len() {
                    return Err(Error::Stale);
                }
                let mut next = now;
                next.apply(self.seed, action)?;
                self.commands.push(action);
                self.cut += 1;
            }
            Event::Seek { cut } if cut <= self.commands.len() => self.cut = cut,
            Event::Latest => self.cut = self.commands.len(),
            Event::Branch | Event::Again => {
                if now.phase == End {
                    self.previous = Some(self.commands.clone());
                }
                if matches!(event, Event::Again) {
                    self.cut = 0;
                }
                self.commands.truncate(self.cut);
            }
            _ => return Err(Error::Invalid("Unknown journal position")),
        }
        Ok(())
    }
    pub fn view(&self) -> Result<Value> {
        let (s, journal) = replay(
            self.seed,
            self.commands
                .get(..self.cut)
                .ok_or(Error::Invalid("Invalid position"))?,
        )?;
        let old = self.cut < self.commands.len();
        let card = |v: &View| -> Result<Value> {
            let r = v.resources()?;
            let [a, b] = v.coverage();
            Ok(json!([a, b, r.money.used, r.copper.free]))
        };
        let comparison = if let Some(before) = &self.previous
            && s.phase == End
            && !old
        {
            let (prior, _) = replay(self.seed, before)?;
            if prior.phase != End {
                return Err(Error::Invalid("Unfinished comparison"));
            }
            let diff = before
                .iter()
                .zip(&self.commands)
                .enumerate()
                .find(|(_, (a, b))| a != b)
                .map(|(i, (a, b))| {
                    format!(
                        "Decision {} changed from “{}” to “{}”.",
                        i + 1,
                        a.name(),
                        b.name()
                    )
                });
            Some(
                json!({"card":card(&prior)?,"difference":diff.unwrap_or_else(||"Both paths followed the same orders.".into())}),
            )
        } else {
            None
        };
        Ok(
            json!({"state":s,"journal":journal,"cut":self.cut,"length":self.commands.len(),
            "old":old,"resources":s.resources()?,"coverage":s.coverage(),"choices":s.choices()?,
            "card":card(&s)?,"comparison":comparison,"order":s.order.map(Action::name)}),
        )
    }
}
