//! The sums for setting, detecting and disarming traps (traps plan PR 2).
//! Setting: Stealth › Traps › Setting caps the set trap's quality.
//! Detecting: once a second within reach, as Search finds secret doors
//! (`search`'s hashed roll): passively at its passive chance, searching at
//! its searching chance, Detect Traps at twice that; a better or poisoned
//! trap is harder. Disarming: Traps › Disarming against the same; failing
//! badly sets it off. First guesses where the owner decided nothing.

use super::{SetTrap, TrapPiece};
use crate::combat::quality_factor;
use crate::id::Id;
use crate::item::Quality;
use crate::search::{MOST_PER_MILLE, door_chance_per_mille, finds_door};

/// The skills traps use, by path.
pub const SETTING: &str = "stealth/traps/setting";
pub const DISARMING: &str = "stealth/traps/disarming";
pub const DODGING: &str = "athletics/dodging";
pub const OBSERVATION: &str = "survival/observation";
pub const TRAPPING: &str = "survival/hunting/trapping";

/// How much harder a poisoned trap is to find and disarm, per mille added
/// to its quality's factor.
pub const POISONED_HARDER: u64 = 250;
/// Disarming's chance at no skill and median attributes against a Common
/// trap, what each percent of Disarming adds, and its bounds, per mille.
pub const DISARM_BASE: u64 = 300;
pub const DISARM_PER_PERCENT: u64 = 6;
pub const DISARM_BOUNDS: (u64, u64) = (50, 950);

/// The best quality Traps › Setting at `percent` (0 to 100) sets a trap at.
pub const fn skill_quality(percent: u32) -> Quality {
    match percent {
        0..10 => Quality::Poor,
        10..30 => Quality::Common,
        30..50 => Quality::Uncommon,
        50..70 => Quality::Rare,
        70..90 => Quality::Epic,
        _ => Quality::Legendary,
    }
}

/// The quality a trap of `item` quality is set at by someone at `percent`
/// Setting: the lesser of the two.
pub fn set_quality(item: Quality, percent: u32) -> Quality {
    item.min(skill_quality(percent))
}

impl SetTrap {
    /// How hard it is to find or disarm, per mille: its quality's factor,
    /// more when poisoned.
    pub fn difficulty(&self) -> u64 {
        let poisoned = if self.coating.is_some() {
            POISONED_HARDER
        } else {
            0
        };
        quality_factor(self.quality) + poisoned
    }
}

/// How someone is looking for traps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    /// Not looking: still a small chance.
    Passing,
    /// Searching (`ability::Ability::Search`): it says only "trap here".
    Searching,
    /// Detect Traps used: twice Search's chance, and the kind.
    Detecting,
}

/// The chance a second of finding one trap in reach, per mille, by `look`,
/// Perception and Observation (`movement::FULL` at 100%), against its
/// `difficulty`: Search's door chances, Detect Traps twice searching's.
pub fn find_per_mille(look: Look, perception: u16, observation: u32, difficulty: u64) -> u32 {
    let base = match look {
        Look::Passing => door_chance_per_mille(false, perception, observation),
        Look::Searching => door_chance_per_mille(true, perception, observation),
        Look::Detecting => 2 * door_chance_per_mille(true, perception, observation),
    };
    let chance = u64::from(base) * 1000 / difficulty.max(1);
    (chance as u32).min(MOST_PER_MILLE)
}

/// Whether `character` finds the trap at `cell` on map `map` in `second`
/// at `per_mille`: Search's hashed roll, never twice for the same second.
pub fn finds_trap(character: Id, map: u32, cell: (i32, i32), second: u64, per_mille: u32) -> bool {
    let cell = (i64::from(cell.0), i64::from(cell.1));
    finds_door(character, map, cell, second, per_mille)
}

/// What each part of a puzzle safety divides disarming's chance by.
pub const PUZZLE_DISARM_DIVISOR: u32 = 2;

impl SetTrap {
    /// Disarming it: `disarm_per_mille` against its `difficulty`, divided by
    /// `PUZZLE_DISARM_DIVISOR` for each part of a puzzle safety.
    pub fn disarm_chance(&self, percent: u32, agility: u16, intellect: u16) -> u32 {
        let chance = disarm_per_mille(percent, agility, intellect, self.difficulty());
        let divisor = PUZZLE_DISARM_DIVISOR.pow(self.part_count() as u32);
        chance / divisor
    }
}

/// What disarming did.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Disarmed {
    /// Safe, its parts left on the ground (`SetTrap::given_back`).
    Done,
    /// Nothing happened; try again.
    Failed,
    /// Failing badly: it went off.
    SetOff,
}

/// Disarming's chance, per mille, at `percent` Disarming with Agility and
/// Intellect (the Traps branch's), against `difficulty`.
pub fn disarm_per_mille(percent: u32, agility: u16, intellect: u16, difficulty: u64) -> u32 {
    let skill = DISARM_BASE + DISARM_PER_PERCENT * u64::from(percent.min(100));
    let mind = (u64::from(agility) + u64::from(intellect)) / 2;
    let chance = skill * mind / 100 * 1000 / difficulty.max(1);
    chance.clamp(DISARM_BOUNDS.0, DISARM_BOUNDS.1) as u32
}

/// What a `roll` (0 to 999) does at `per_mille`: under it disarmed; in the
/// worse half of the rest, set off.
pub fn disarm(per_mille: u32, roll: u32) -> Disarmed {
    let bad = per_mille + (1000 - per_mille.min(1000)) / 2;
    match roll {
        r if r < per_mille => Disarmed::Done,
        r if r >= bad => Disarmed::SetOff,
        _ => Disarmed::Failed,
    }
}

/// How long setting or disarming takes, in milliseconds: 3 s and half a
/// millisecond a gram of the piece, at most 15 s.
pub fn work_ms(piece: TrapPiece) -> u64 {
    (3_000 + u64::from(piece.grams()) / 2).min(15_000)
}
