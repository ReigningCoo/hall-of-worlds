//! Companions (companions plan, `docs/context/design/social.md`): pets and
//! hirelings a character owns, following them everywhere and saved with
//! them, plus escort quests' escortees as hirelings for the quest. A pet
//! fights by instinct, takes stances and learns tricks; a hireling is paid a
//! wage and a share, has morale, and fights by a script with toggles.
//!
//! What a companion is (`Companion`), its stance, tricks, script, toggles,
//! pay and morale; how many may be with you (`Limits` from Social › Animals
//! and Social › Leading, never more than the group's size, hirelings taking
//! group slots: `may_bring`); how many are kept at The Way Inn (`Keeping`:
//! beds and pets' baskets) and whether one more may be owned (`may_own`);
//! what a client asks (`CompanionAsk`) and is told
//! (`CompanionNews`), and why an ask was refused (`CompanionRefusal`, worded
//! in `companion.ftl`); taming a wild animal into a pet (`tame`); training
//! a pet in tricks (`training`) and what it tells of them (`TrickReport`);
//! the hirelings on a town Inn's or Tavern's board each day (`board`);
//! hirelings' wages and coin shares (`wages`) and how their morale moves
//! (`morale_rules`, `gifts`); escortees' patience on the way home (`escort`); the
//! job a hireling is hired for (`Job`); a hireling's own skill sheet
//! (`skills`); what it does with something let go of on it (`fed`); its
//! Character panel's news and moves (`CompanionSheet`, `GearPlace`); its
//! work at a craft (`Work`) with its own things standing in for its
//! owner's (`stand_in`).

mod ask;
pub mod board;
pub mod escort;
pub mod fed;
mod gifts;
mod job;
mod keeping;
mod kind;
mod limits;
mod look;
pub mod mending;
mod morale;
pub mod morale_rules;
mod news;
mod pay;
mod record;
mod refusal;
mod report;
mod script;
mod sheet;
pub mod skills;
mod stance;
pub mod stand_in;
pub mod tame;
pub mod training;
mod trick;
mod wages;
mod work;
mod work_names;
pub mod work_repair;
mod work_task;

pub use ask::CompanionAsk;
pub use board::{Board, Hire, Hireling};
pub use job::Job;
pub use keeping::{Keeping, may_own};
pub use kind::CompanionKind;
pub use limits::{GroupSlots, Limits, WithYou, limit, may_bring};
pub use look::CompanionLook;
pub use morale::{GIFT_CAP, HIRED_MORALE, MORALE_MOST, Morale};
pub use news::{CompanionNews, Owned, ShownCompanion};
pub use pay::{MOST_SHARE, Pay};
pub use record::Companion;
pub use refusal::CompanionRefusal;
pub use report::{Compass, TrickReport};
pub use script::{Kit, Lack, Script, ScriptDef, Toggles};
pub use sheet::{CompanionSheet, GearPlace, GridSpot, SheetVitals};
pub use stance::Stance;
pub use training::{Trained, tricks_most};
pub use trick::Trick;
pub use wages::shares_of;
pub use work::{Task, Work, WorkStop, Worked, Working};

#[cfg(test)]
mod escort_tests;
#[cfg(test)]
mod fed_tests;
#[cfg(test)]
mod mending_tests;
#[cfg(test)]
mod morale_tests;
#[cfg(test)]
mod script_tests;
#[cfg(test)]
mod skills_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod training_tests;
#[cfg(test)]
mod wages_tests;
