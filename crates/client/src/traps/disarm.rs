//! Disarm Trap used: the known trap within reach (a cell of the player, as
//! the server checks) asked for at once, the nearest if several; with none,
//! the player chooses one on the map (`choosing.rs`) and walks beside it
//! first (`pending.rs`).

use shared::id::Id;
use shared::trap::KnownTrap;

/// How far the player reaches to disarm or set, in cells either way.
pub(super) const REACH: i64 = 1;

/// Whether cell `(x, y)` is within reach of the player at `player`.
pub(super) fn in_reach((x, y): (i64, i64), player: (i64, i64)) -> bool {
    (x - player.0).abs().max((y - player.1).abs()) <= REACH
}

/// The known trap nearest `cell` within `within` cells of it, if any.
pub(super) fn nearest(traps: &[KnownTrap], cell: (i64, i64), within: i64) -> Option<Id> {
    (traps.iter())
        .map(|trap| {
            let (x, y) = trap.at.cell();
            let away = (i64::from(x) - cell.0)
                .abs()
                .max((i64::from(y) - cell.1).abs());
            (away, trap.id)
        })
        .filter(|&(away, _)| away <= within)
        .min_by_key(|&(away, _)| away)
        .map(|(_, id)| id)
}
