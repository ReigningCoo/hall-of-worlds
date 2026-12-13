//! When mobs think (mob combat abilities plan PR 8). Acting is cheap and goes
//! on every turn: a mob carries on with what it is doing. Thinking (scoring
//! its choices, `choice::choose`) comes on a timer by its category and what it
//! is about (`cadence`), sooner when something wakes it (`Wake`), slower far
//! from every player, and no more mobs a tick on a level than the budget
//! allows (`pick`). What it does is named in the brains' words, intentions
//! (`Intention`), which the brains (`brain`) score; where a category has no
//! trained brain, the hand-written scores choose.

mod around;
mod cadence;
mod category;
mod glance;
mod intention;
mod mind;
mod out_of_reach;
mod pick;
mod state;
mod turn;
mod wake;

pub(super) use around::Around;
pub(crate) use cadence::IN_FIGHT;
pub(crate) use category::Category;
pub(crate) use intention::Intention;
pub(super) use mind::mind_mobs;
pub(crate) use state::Think;
pub(super) use turn::Before;
pub(crate) use wake::Wake;

#[cfg(test)]
mod tests;
