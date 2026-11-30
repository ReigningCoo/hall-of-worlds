//! How true a shot flies (ranged weapons plan PR 4): it leaves along the way
//! aimed, turned by a rolled error within a spread. The spread is the
//! weapon's, narrowed by skill, Perception and quality and widened by broken
//! or deformed ammunition; as an angle, it misses more the further the
//! target is. Whoever is then in its way is hit (`Flight::meets`), the one
//! aimed at or not. First guesses, to tune by playing.

use super::{Family, HeldLauncher};
use crate::combat::{MEDIAN, quality_factor};
use crate::facing::{Heading, TURN};
use crate::rng::Rng;

/// A degree in heading steps.
const DEGREE: u64 = TURN as u64 / 360;
/// The most skill takes off the spread, per mille (at 100%).
const SKILL_NARROWS: u64 = 700;

/// The spread's half-width at no skill, in heading steps: crossbows truest,
/// slings and boomerangs widest.
pub fn base_spread(family: Family) -> u64 {
    DEGREE
        * match family {
            Family::Crossbow => 2,
            Family::Bow | Family::Blowgun => 3,
            Family::Dart | Family::Net | Family::Lasso => 4,
            Family::SpearThrower | Family::Club | Family::Bolas => 5,
            Family::Sling | Family::Boomerang => 6,
        }
}

/// The spread's half-width for this shot, in heading steps: `skill` a
/// percentage, `perception` the shooter's, `accuracy` the ammunition's per
/// cent (`AmmoForm::accuracy_percent`, 100 for a throw).
pub fn spread(held: &HeldLauncher, skill: u64, perception: u16, accuracy: u32) -> u64 {
    let mut spread = base_spread(held.family());
    spread = spread * (1000 - SKILL_NARROWS * skill.min(100) / 100) / 1000;
    spread = spread * (MEDIAN * 1000 / u64::from(perception.max(1))).clamp(500, 2000) / 1000;
    spread = spread * 1000 / quality_factor(held.quality());
    spread * 100 / u64::from(accuracy.max(1))
}

/// The way it flies, aimed `aimed`: turned by up to `spread` either way,
/// most often near the middle (two rolls added).
pub fn deviate(aimed: Heading, spread: u64, rng: &mut Rng) -> Heading {
    let spread = spread.min(u64::from(TURN) / 4);
    let roll = rng.range_u64(0, spread + 1) + rng.range_u64(0, spread + 1);
    aimed.turned(roll as i32 - spread as i32)
}
