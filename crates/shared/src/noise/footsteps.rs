//! How loud someone's footsteps are: walking, more in armour, less sneaking
//! (`ability::Ability::Sneak`), and less again by the Sneaking skill
//! (`stealth/sneaking`); more searching (`ability::Ability::Search`), which
//! moves at a sneaking pace without its quiet.

use crate::bonus::armour_grams;
use crate::item::Item;
use crate::movement::{FULL, MOVEMENT_SKILLS};
use crate::skill::Skills;
use crate::spot::CELL_SPAN;

/// How far walking is heard in the open by normal hearing, in cells.
pub const WALK_CELLS: u32 = 5;

/// Grams of worn armour that add a cell to it: 5 kg (full plate, about 25 kg,
/// adds 5).
pub const ARMOUR_GRAMS_PER_CELL: u32 = 5_000;

/// What sneaking leaves of it at 0% Sneaking, per mille: half.
pub const SNEAK_WORST_PER_MILLE: u32 = 500;

/// The same at 100% Sneaking: an eighth.
pub const SNEAK_BEST_PER_MILLE: u32 = 125;

/// What searching makes of it, per mille: a quarter louder, feeling about
/// (owner, 2026-12-09).
pub const SEARCH_PER_MILLE: u32 = 1250;

/// What lying snow leaves of them, per mille, on outside cells (fog plan PR 3,
/// owner: about half; a first guess). Only footsteps: blows, spells, doors,
/// calls and shots sound as loud.
pub const SNOW_STEP_PER_MILLE: u32 = 500;

/// What footsteps are made of.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Footsteps {
    /// Sneak is on.
    pub sneaking: bool,
    /// Search is on (and Sneak isn't: they turn each other off).
    pub searching: bool,
    /// The Sneaking skill's value, up to `movement::FULL`.
    pub skill: u32,
    /// The worn armour's own weight (`bonus::armour_grams`).
    pub armour_grams: u32,
    /// Stepping on lying snow (`dungeon::Level::snow_at`).
    pub on_snow: bool,
}

impl Footsteps {
    /// Someone's: sneaking, searching or neither, with their skills and what
    /// they wear.
    pub fn of(sneaking: bool, searching: bool, skills: &Skills, worn: &[Item]) -> Self {
        Self {
            sneaking,
            searching,
            skill: skills.value(MOVEMENT_SKILLS.sneaking),
            armour_grams: armour_grams(worn),
            on_snow: false,
        }
    }

    /// The same steps, on lying snow or not.
    pub fn in_snow(self, on_snow: bool) -> Self {
        Self { on_snow, ..self }
    }

    /// How far they are heard in the open by normal hearing, in units.
    pub fn loudness(self) -> u32 {
        let span = CELL_SPAN as u64;
        let walking = u64::from(WALK_CELLS) * span;
        let armour = u64::from(self.armour_grams) * span / u64::from(ARMOUR_GRAMS_PER_CELL);
        let loud = walking + armour;
        let kept = u64::from(self.kept_per_mille());
        let snow = match self.on_snow {
            true => u64::from(SNOW_STEP_PER_MILLE),
            false => 1000,
        };
        (loud * kept / 1000 * snow / 1000) as u32
    }

    /// What sneaking (by the skill) or searching makes of them, per mille.
    pub fn kept_per_mille(self) -> u32 {
        match self.sneaking {
            false if self.searching => SEARCH_PER_MILLE,
            false => 1000,
            true => {
                let skill = u64::from(self.skill.min(FULL));
                let gained = u64::from(SNEAK_WORST_PER_MILLE - SNEAK_BEST_PER_MILLE) * skill;
                SNEAK_WORST_PER_MILLE - (gained / u64::from(FULL)) as u32
            }
        }
    }
}
