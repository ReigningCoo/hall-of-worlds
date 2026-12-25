//! The Defend ability (shields plan PR 5, owner 2026-12-01): raising the
//! guard for a moment, with the held shield or else the weapon, on top of
//! the always-on block by facing (`block.rs`). It spends an action's energy,
//! raises Defence power for `GUARD_SECONDS` (`Source::Defending`, read by
//! `Guard`), and then recharges for `RECHARGE_SECONDS` from its use
//! (`Source::DefendRecharge`): meanwhile attacks wind up slower, and with a
//! shield held moves cost more by how much of the bearer it covers: about
//! nothing for a buckler, about a third more for the largest kite. Both are
//! effects on the sheet, so the client predicts them as the server rules.

use crate::body::Layout;
use crate::bonus::{Bonus, Effect, EndsOn, PER_CENT, Source, Stat};
use crate::creature::CreatureKind;
use crate::energy::ACTION_TICKS_PER_SECOND;
use crate::item::Item;
use crate::sheet::Sheet;
use crate::shield::{MOST_COVER, cover_of};

use super::{HeldShield, UNARMED_COST};

/// What raising the guard costs: an action's energy, a bare-handed blow's
/// (half a second at normal speed).
pub const DEFEND_COST: u32 = UNARMED_COST;

/// How long the guard stays raised, in seconds (owner: about 2).
pub const GUARD_SECONDS: u64 = 2;

/// How much higher Defence power is meanwhile, in percent (a first guess).
pub const GUARD_PERCENT: i32 = 50;

/// How long until Defend can be used again, in seconds from its use, the
/// raised guard included (a first guess).
pub const RECHARGE_SECONDS: u64 = 6;

/// How much longer attacks wind up while it recharges, in percent (a first
/// guess), with or without a shield.
pub const WIND_UP_PERCENT: i32 = 50;

/// The cover, per mille, a shield may have and still cost nothing to move
/// with: a buckler's.
pub const FREE_COVER: u32 = 150;

/// The most moves cost more while it recharges, in percent: a shield
/// covering as much as any can (`MOST_COVER`), the largest kite.
pub const MOST_MOVE_PERCENT: u32 = 33;

fn seconds(seconds: u64) -> u64 {
    seconds * ACTION_TICKS_PER_SECOND as u64
}

/// How much more moves cost while Defend recharges, in thousandths of a
/// percent (`Bonus::percent`), with `held` in the hand of a `kind`: 0 with
/// none, or with one covering no more than `FREE_COVER`.
pub fn move_slowing(held: Option<&HeldShield>, kind: CreatureKind) -> u32 {
    let frame = Layout::of(kind).and_then(|layout| layout.worn_frame());
    let (Some(held), Some((frame, _))) = (held, frame) else {
        return 0;
    };
    let cover = cover_of(held.face_cm2, held.size, (&frame, kind.def().size));
    let over = u64::from(cover.saturating_sub(FREE_COVER));
    let most = u64::from(MOST_COVER - FREE_COVER);
    (over * u64::from(MOST_MOVE_PERCENT) * PER_CENT as u64 / most) as u32
}

/// The effects Defend lays on at `now` (in action ticks) for a `kind`
/// holding `held` (or no shield): the raised guard, and the recharge.
pub fn defend(now: u64, held: Option<&HeldShield>, kind: CreatureKind) -> [Effect; 2] {
    let guard = Effect {
        source: Source::Defending,
        bonuses: vec![Bonus::percent(Stat::Defence, GUARD_PERCENT * PER_CENT)],
        start: now,
        end: Some(now + seconds(GUARD_SECONDS)),
        ends_on: EndsOn::NOTHING,
    };
    let mut bonuses = vec![Bonus::percent(Stat::WindUp, WIND_UP_PERCENT * PER_CENT)];
    let moving = move_slowing(held, kind);
    if moving > 0 {
        bonuses.push(Bonus::percent(Stat::MoveCost, moving as i32));
    }
    let recharge = Effect {
        source: Source::DefendRecharge,
        bonuses,
        start: now,
        end: Some(now + seconds(RECHARGE_SECONDS)),
        ends_on: EndsOn::NOTHING,
    };
    [guard, recharge]
}

/// Whether Defend is still recharging at `now`, among these effects.
pub fn recharging<'a>(effects: impl IntoIterator<Item = &'a Effect>, now: u64) -> bool {
    (effects.into_iter()).any(|e| e.source == Source::DefendRecharge && e.lasts(now))
}

/// Defend's recharge, for the bar's wait: its start and end ticks, if it
/// lasts at `now`.
pub fn recharge_span<'a>(
    effects: impl IntoIterator<Item = &'a Effect>,
    now: u64,
) -> Option<(u64, u64)> {
    let effect =
        (effects.into_iter()).find(|e| e.source == Source::DefendRecharge && e.lasts(now))?;
    Some((effect.start, effect.end?))
}

impl Sheet {
    /// What its moves on a level cost at `now`, per mille (`Stat::MoveCost`
    /// from its effects and what it wears, a slung shield's; 1000 with none),
    /// for `energy::paced_move`.
    pub fn move_cost_per_mille(&self, worn: &[Item], now: u64) -> u64 {
        self.totals(worn, now).per_mille(Stat::MoveCost)
    }
}

#[cfg(test)]
mod tests;
