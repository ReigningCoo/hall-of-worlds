//! Defend (shields plan PR 5) as the client sees it: whether it has
//! recharged, from the effects on the sheet at the server's tick
//! (`shared::combat::recharging`), as the server checks; how much of the
//! recharge is left, for its slot's shade (`wait.rs`); and whether an enemy
//! is near enough to raise the guard against by itself (`use_ability.rs`).

use shared::combat::{Body, recharge_span, within};
use shared::dungeon::Level;
use shared::sheet::Sheet;
use shared::spot::CELL_SPAN;

use crate::common::ServerTick;

/// How near an enemy targeted must be for Defend to be raised by itself, in
/// units between middles: two cells.
const NEAR: u64 = 2 * CELL_SPAN as u64;

/// The server's tick now, in whole ticks, if it has said one.
fn tick_now(clock: &ServerTick, elapsed: f64) -> Option<u64> {
    clock.now(elapsed).map(|tick| tick as u64)
}

/// Whether Defend can be used again: its recharge is over (or the server has
/// not said the tick yet, and it will check).
pub(super) fn recharged(sheet: &Sheet, clock: &ServerTick, elapsed: f64) -> bool {
    tick_now(clock, elapsed).is_none_or(|now| recharge_span(&sheet.effects.0, now).is_none())
}

/// How much of Defend's recharge is left, from 1 when it began to 0 when it
/// is over.
pub(super) fn recharge_left(sheet: &Sheet, clock: &ServerTick, elapsed: f64) -> f32 {
    let Some(now) = clock.now(elapsed) else {
        return 0.0;
    };
    let Some((start, end)) = recharge_span(&sheet.effects.0, now as u64) else {
        return 0.0;
    };
    let whole = end.saturating_sub(start).max(1) as f64;
    ((end as f64 - now) / whole).clamp(0.0, 1.0) as f32
}

/// Whether an enemy at `them` is near enough to raise the guard against.
pub(super) fn near(level: &Level, me: &Body, them: &Body) -> bool {
    within(level, me, them, NEAR)
}

#[cfg(test)]
mod tests;
