//! Noise (mob behaviour plan PR 6): a sound made at a place with a loudness,
//! muffled by walls and closed doors between, and heard by a listener by its
//! hearing and how far away it is, with a roll from a hash. Both sides use it:
//! the server for whether mobs hear, the client for the sneaking eye.

mod footsteps;
mod hear;
mod loudness;
mod muffle;

pub use footsteps::{
    ARMOUR_GRAMS_PER_CELL, Footsteps, SEARCH_PER_MILLE, SNEAK_BEST_PER_MILLE,
    SNEAK_WORST_PER_MILLE, SNOW_STEP_PER_MILLE, WALK_CELLS,
};
pub use hear::{Hearer, chance, heard, heard_share, hearing_per_mille, reach, roll};
pub use loudness::Loudness;
pub use muffle::{DOOR_PER_MILLE, WALL_PER_MILLE, muffled};

use crate::spot::{CELL_SPAN, Spot};

/// What made a noise.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Source {
    /// Someone walking (`Footsteps`).
    Footsteps,
    /// A blow being wound up or landing (`Noise::blow` by the weapon's
    /// `Loudness`; `cells` is an ordinary one's).
    Blow,
    /// A spell being cast.
    Spell,
    /// A door opened.
    Door,
    /// A door kicked.
    DoorKicked,
    /// An alarm call (`behaviour::Alarm`: its loudness by race).
    Call,
    /// A shot loosed or a throw (a bowstring's snap, a sling's whirr).
    Shot,
    /// A shot or throw striking something: a wall, armour, flesh, the floor.
    Impact,
    /// An alarm trap's bell (traps plan PR 2).
    Trap,
    /// Noisy work begun: a tree chopped at, kindling split, hammering.
    Work,
    /// Something taken from a heap of coins (`Noise::coins`).
    Coins,
}

impl Source {
    /// How far each is heard in the open by normal hearing, in cells (first
    /// guesses, Claude's, to check in play; a fight's 8 as before).
    pub const fn cells(self) -> u32 {
        match self {
            Self::Footsteps => WALK_CELLS,
            Self::Blow => 8,
            Self::Spell => 6,
            Self::Door => 5,
            Self::DoorKicked => 12,
            Self::Call => 12,
            Self::Shot => 4,
            Self::Impact => 6,
            Self::Trap => 16,
            Self::Work => 8,
            Self::Coins => 4,
        }
    }
}

/// A noise made somewhere on a level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Noise {
    pub source: Source,
    pub at: Spot,
    /// How far it is heard in the open by normal hearing, in units (240 a
    /// cell).
    pub loudness: u32,
}

impl Noise {
    /// A noise of `source` at `at`, at its usual loudness.
    pub const fn new(source: Source, at: Spot) -> Self {
        Self {
            source,
            at,
            loudness: source.cells() * CELL_SPAN as u32,
        }
    }

    /// A blow wound up at `at` with a weapon this loud
    /// (`combat::Weapon::loudness`): a cosh near silent, a whip's crack
    /// carrying twice a fight's usual.
    pub const fn blow(at: Spot, loudness: Loudness) -> Self {
        Self {
            source: Source::Blow,
            at,
            loudness: loudness.blow_cells() * CELL_SPAN as u32,
        }
    }

    /// Footsteps at `at`, as loud as `steps` makes them.
    pub fn footsteps(at: Spot, steps: Footsteps) -> Self {
        Self {
            source: Source::Footsteps,
            at,
            loudness: steps.loudness(),
        }
    }

    /// Something taken from a heap of coins at `at` by someone whose footsteps
    /// are `hands`: as much quieter sneaking, and by the skill, as those are.
    pub fn coins(at: Spot, hands: Footsteps) -> Self {
        let noise = Self::new(Source::Coins, at);
        Self {
            loudness: noise.loudness * hands.kept_per_mille() / 1000,
            ..noise
        }
    }

    /// An alarm call carrying `cells` (`behaviour::Alarm::loudness`).
    pub const fn call(at: Spot, cells: u16) -> Self {
        Self {
            source: Source::Call,
            at,
            loudness: cells as u32 * CELL_SPAN as u32,
        }
    }
}

#[cfg(test)]
mod share_tests;
#[cfg(test)]
mod tests;
