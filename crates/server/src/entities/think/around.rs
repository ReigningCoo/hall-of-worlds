//! `Around`: what a level holds as its mobs think, gathered once a tick.

use shared::behaviour::Behaviours;
use shared::dungeon::Level;
use shared::grimoire::Grimoire;

use super::super::Spot;
use super::super::brain::{Brains, Wellbeing};
use super::super::choice::Other;
use super::super::desire::Lying;
use super::super::noise::Made;

/// Everything on a level its mobs sense and think about this tick.
pub(in crate::entities) struct Around<'a> {
    pub level: &'a Level,
    /// The noises made there (`noise`).
    pub made: &'a [Made],
    /// Its mobs as they stood at the start of the tick.
    pub others: &'a [Other],
    /// The players there who can be noticed.
    pub spots: &'a [Spot],
    /// Those players and every mob, as mobs see them (`foes::with_mobs`).
    pub creatures: &'a [Spot],
    /// Where every player there stands, god mode too.
    pub standing: &'a [(i64, i64)],
    /// The open fires there.
    pub fires: &'a [(i64, i64)],
    /// The bags lying there (`desire`).
    pub lying: &'a [Lying],
    pub behaviours: &'a Behaviours,
    pub grimoire: &'a Grimoire,
    /// How every mob there is (`brain::wellbeing_of`).
    pub wellbeing: &'a [Wellbeing],
    /// The brains its mobs think with.
    pub brains: &'a Brains,
}
