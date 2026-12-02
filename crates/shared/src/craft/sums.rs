//! The sums every craft shares (crafting foundations PR 2, moved here from
//! Alchemy unchanged, so Alchemy's and Cooking's numbers stay the same): a
//! process's chance, 100% + the craft's skill%, halved for each step beyond
//! ⌈√skill%⌉ and each other halving a craft adds; whole quality steps from
//! sub-skills; luck. Whole numbers only, in hundredths of a percent.

use crate::item::Quality;

/// A chance of 100%, in hundredths of a percent.
pub const CERTAIN: u32 = 10_000;

/// Rolls (of `CERTAIN`) under this give two steps more: 0.1%.
pub const LUCKY_TWICE: u32 = 10;
/// Rolls under this (and not under `LUCKY_TWICE`) give a step more: 1%.
pub const LUCKY_ONCE: u32 = LUCKY_TWICE + 100;

/// The whole square root of `n`, rounded up: 0 → 0, 1 → 1, 2 → 2, 4 → 2, 5 → 3.
pub fn square_root_up(n: u32) -> u32 {
    let root = crate::brewing::square_root(n);
    if root * root < n { root + 1 } else { root }
}

/// How many steps a process may have before its chance halves:
/// ⌈√skill%⌉, at least 1 (1 untrained, 10 at 100%).
pub fn steps_allowed(skill_percent: u32) -> u32 {
    square_root_up(skill_percent.min(100)).max(1)
}

/// The chance, in hundredths of a percent (`CERTAIN` is 100%), of a process of
/// `steps` steps with `extra` other halvings (Alchemy's herb kinds over the
/// mortar's limit): 100% + skill%, halved (rounded down) once per step beyond
/// `steps_allowed` and once per extra.
pub fn chance(skill_percent: u32, steps: u32, extra: u32) -> u32 {
    let skill = skill_percent.min(100);
    let halvings = steps.saturating_sub(steps_allowed(skill)) + extra;
    (CERTAIN + skill * 100).checked_shr(halvings).unwrap_or(0)
}

/// Whether a process with this chance works, for the server's `roll` from
/// 0 to `CERTAIN` − 1.
pub fn succeeds(chance: u32, roll: u32) -> bool {
    roll < chance
}

/// Whole quality steps the sub-skills add: `steps` × the mean of `roots`
/// (the ∛ of each sub-skill used, each tool once) ÷ 10, rounded down once;
/// none without roots.
pub fn skill_steps(steps: u32, roots: &[u32]) -> u32 {
    if roots.is_empty() {
        return 0;
    }
    steps * roots.iter().sum::<u32>() / (roots.len() as u32 * 10)
}

/// `quality` moved `by` steps, kept from Poor to Legendary (no craft makes an
/// Artifact).
pub fn moved(quality: Quality, by: i32) -> Quality {
    let at = Quality::ALL.iter().position(|&q| q == quality).unwrap_or(0) as i32;
    let legendary = Quality::ALL.len() as i32 - 2;
    Quality::ALL[(at + by).clamp(0, legendary) as usize]
}

/// Steps luck adds on success, for the server's `roll` from 0 to `CERTAIN` −
/// 1: 2 at 0.1%, 1 at 1%, otherwise none.
pub fn luck_steps(roll: u32) -> i32 {
    match roll {
        r if r < LUCKY_TWICE => 2,
        r if r < LUCKY_ONCE => 1,
        _ => 0,
    }
}
