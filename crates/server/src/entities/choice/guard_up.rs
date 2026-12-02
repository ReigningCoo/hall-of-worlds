//! Mobs raising their guard (shields plan PR 9): Defend (`combat::defend`)
//! scored against striking when the one a mob fights has just hurt it and
//! Defend isn't recharging. One holding a shield raises it more often than
//! one with only a weapon, which gains less by it (first guesses).

use shared::combat::{DEFEND_COST, defend, recharging};
use shared::id::Id;

use super::super::Mob;
use crate::combat::luck;

/// How long after someone's blow a mob still counts itself attacked by them,
/// in action ticks: 3 seconds.
pub(crate) const ATTACKED_TICKS: u64 = 3 * 20;

/// Defend's score, in 100, against striking: holding a shield, or not.
pub(crate) const SHIELD_SCORE: u64 = 70;
pub(crate) const WEAPON_SCORE: u64 = 20;

/// Whether a mob raises its guard rather than strike: `attacked` lately by
/// the one it fights, Defend not `recharging`, and its score (by whether it
/// holds a `shield`) beating `roll` (0 to 99).
pub(crate) fn raises_guard(attacked: bool, recharging: bool, shield: bool, roll: u64) -> bool {
    let score = if shield { SHIELD_SCORE } else { WEAPON_SCORE };
    attacked && !recharging && roll < score
}

/// A mob fighting `after`, in reach of them, may Defend at `tick` instead of
/// striking: its guard raised and the recharge laid on it, as a player's
/// are. What it cost, if it did.
pub(in crate::entities) fn defend_turn(mob: &mut Mob, after: Id, tick: u64) -> Option<u32> {
    let since = tick.saturating_sub(ATTACKED_TICKS);
    let attacked = mob.harmed_by.harmed_since(after, since);
    let waiting = recharging(mob.spells.effects(), tick);
    let shield = mob.wielded.shield;
    let roll = luck(tick, mob.id, after).range_u64(0, 100);
    if !raises_guard(attacked, waiting, shield.is_some(), roll) {
        return None;
    }
    for effect in defend(tick, shield.as_ref(), mob.kind) {
        mob.spells.lay(effect);
    }
    mob.refresh_spells(tick);
    Some(DEFEND_COST)
}
