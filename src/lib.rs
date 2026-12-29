//! Deterministic game operations. Hosts supply every input, including storage replies.
pub mod climate;
pub mod delta;
pub mod dst;
pub mod ecodyco;
pub mod futures;
pub mod heatwave;
pub mod protocol;
pub mod session;
pub mod world;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    Invalid(&'static str),
    #[error("Plan refused: {0}")]
    Refused(String),
    #[error("Accounting error in {0}")]
    Balance(&'static str),
    #[error("The draft or its parent has changed. Preview the current plan again.")]
    Stale,
    #[error("This decision ID is already bound to another plan.")]
    Conflict,
    #[error("Incompatible save. Check the scenario, content and engine versions.")]
    Version,
    #[error("Invalid record: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Replay differs at {0}")]
    Replay(String),
}
pub type Result<T> = std::result::Result<T, Error>;

// Delta journals and DST records hash the original edition text, including
// the game's name in the rules and the basin module's opening comment.
fn v1_text(source: &str) -> String {
    source.replacen("worldcouncil", "Waybearing", 1)
}

// SplitMix64, version 1. Counters are addressed, never shared across streams.
// Wrapping is part of the generator, never part of a resource account.
pub fn draw(seed: u32, stream: u32, counter: u32) -> u32 {
    let mut x = ((u64::from(seed) << 32) | u64::from(stream))
        .wrapping_add((u64::from(counter) + 1).wrapping_mul(0x9e3779b97f4a7c15));
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    (x ^ (x >> 31)) as u32
}
