//! Held by a trap (traps plan PR 2): breaking free of a snare, jaws or a net
//! and climbing out of a pit, a Strength and Agility check against the
//! trap's quality once a second (Claude's first guess, in the plan). The
//! hold itself is a `ranged::Tangle` laid on a second at a time
//! (`harm::held`) until the check passes.

use super::Device;
use crate::combat::quality_factor;
use crate::item::Quality;

/// A hold is laid on this long at a time while it lasts.
pub const HOLD_STEP_MS: u64 = 1_000;
/// The chance a second of breaking free or climbing out at median Strength
/// and Agility against a Common trap, per mille, and its bounds.
pub const FREE_PER_MILLE: u32 = 150;
pub const FREE_BOUNDS: (u32, u32) = (20, 800);
/// Steel jaws are this much harder to break free of, per mille.
pub const JAWS_PER_MILLE: u32 = 500;

/// One second's chance of getting out of `device` of `quality`, per mille,
/// for a creature of this Strength and Agility (a pit's climb by Athletics
/// › Climbing, `climbing` 0 to 100%, up to twice as likely): by their sum
/// against the median's, less for a better trap.
pub fn free_per_mille(
    device: Device,
    quality: Quality,
    strength: u16,
    agility: u16,
    climbing: u32,
) -> u32 {
    let body = u64::from(strength) + u64::from(agility);
    let mut chance = u64::from(FREE_PER_MILLE) * body / 200;
    match device {
        Device::JawTrap => chance = chance * u64::from(JAWS_PER_MILLE) / 1000,
        Device::Pit { .. } => chance = chance * (100 + u64::from(climbing.min(100))) / 100,
        _ => {}
    }
    let chance = chance * 1000 / quality_factor(quality);
    (chance as u32).clamp(FREE_BOUNDS.0, FREE_BOUNDS.1)
}

/// Whether a second's `roll` (0 to 999, `harm::roll`) gets out.
pub fn gets_free(
    device: Device,
    quality: Quality,
    (strength, agility): (u16, u16),
    climbing: u32,
    roll: u32,
) -> bool {
    roll < free_per_mille(device, quality, strength, agility, climbing)
}
