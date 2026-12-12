//! Critical hits (mob behaviour plan PR 7): for now only sneak attacks, a blow
//! landing on a mob caught off guard (`alertness::Wariness::off_guard`:
//! Unaware, or Alert but not yet turned to what it heard) is always one. Kept as its own rule so later critical hits (chances by skill,
//! weak spots) build on it. A weapon's hidden part used for the first time
//! against someone in a fight is one too (blunt weapons plan PR 9). Either
//! doubles the harm; both together don't double it again.
//!
//! Any blow or shot may also be a critical by skill (combat feedback plan PR 2,
//! owner 2026-12-12): the weapon skill against the defender's Defence, nothing
//! up to `SKILL_CRITICAL_FROM`%, about `SKILL_CRITICAL_MOST` per mille at full
//! skill against none. It is rolled from the blow's own luck without taking a
//! draw from it, so the rest of the blow rolls as it did.

use crate::rng::{Rng, Seed};
use crate::vitals::Points;

/// The weapon skill, as a percentage, below which a blow is never a critical
/// by skill.
pub const SKILL_CRITICAL_FROM: u64 = 10;

/// The chance of a critical by skill at full skill against no Defence, per
/// mille (owner, 2026-12-12: about 10%).
pub const SKILL_CRITICAL_MOST: u64 = 100;

/// How many times its harm a critical hit does.
pub const CRITICAL_TIMES: u32 = 2;

/// Why a blow is a critical hit, if it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Critical {
    /// It landed on someone caught off guard.
    Unaware,
    /// A weapon's hidden part, the first time against them in a fight
    /// (`hidden.rs`, blunt weapons plan PR 9).
    Hidden,
    /// Luck and skill: the weapon skill against Defence (`skill_chance`).
    Skill,
}

/// The chance of a critical by skill, per mille: `attack_percent` weapon skill
/// against `defence_percent` Defence (`aim::aim`'s measure), ramping up from
/// nothing at `SKILL_CRITICAL_FROM`%. A master against a novice about 10%,
/// equal masters about 5%.
pub fn skill_chance(attack_percent: u64, defence_percent: u64) -> u64 {
    let aim = super::aim::aim(attack_percent, defence_percent);
    let over = attack_percent.min(100).saturating_sub(SKILL_CRITICAL_FROM);
    aim * over * SKILL_CRITICAL_MOST / (100 - SKILL_CRITICAL_FROM) / 1000
}

/// Whether a blow at these skills is a critical by skill, rolled from `rng`
/// (the blow's luck) without moving it on.
pub fn rolls_skill_critical(attack_percent: u64, defence_percent: u64, rng: &Rng) -> bool {
    let chance = skill_chance(attack_percent, defence_percent);
    let seed = Seed::new(rng.clone().next_u64()).derive("critical");
    chance > 0 && seed.rng().range_u64(0, 1000) < chance
}

impl Critical {
    /// A blow on someone `unaware` (caught off guard): always a critical.
    pub const fn of_blow(unaware: bool) -> Option<Self> {
        match unaware {
            true => Some(Self::Unaware),
            false => None,
        }
    }

    /// A blow by a hidden part met for the first time this fight
    /// (`Revealed::struck`): always a critical.
    pub const fn of_hidden(first: bool) -> Option<Self> {
        match first {
            true => Some(Self::Hidden),
            false => None,
        }
    }

    /// A blow that rolled a critical by skill (`Hit::skilled`).
    pub const fn of_skill(skilled: bool) -> Option<Self> {
        match skilled {
            true => Some(Self::Skill),
            false => None,
        }
    }

    /// The harm a critical does instead of `harm`.
    pub const fn harm(self, harm: Points) -> Points {
        Points(harm.0.saturating_mul(CRITICAL_TIMES))
    }
}

/// `harm` as it lands, critical or not.
pub const fn critical_harm(harm: Points, critical: Option<Critical>) -> Points {
    match critical {
        Some(critical) => critical.harm(harm),
        None => harm,
    }
}
