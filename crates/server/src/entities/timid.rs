//! Timid mobs (owner, 2026-11-07): they keep a distance from everyone, more
//! the less they like them, and only step away while someone is nearer than
//! that. Caught next to someone they are unfriendly to, they strike once and
//! then step away, so one backed into a corner fights; cornered, any fleeing
//! mob may break out instead (`breakout`).

use shared::creature::Temper;
use shared::sheet::Feeling;

use super::{Doing, Mob, Spot, cells_apart};

/// Friends are kept one empty cell away.
const FRIEND_APART: i64 = 2;
/// Strangers, five cells.
const STRANGER_APART: i64 = 5;
/// Enemies, ten cells.
pub(super) const ENEMY_APART: i64 = 10;

pub(super) fn is_timid(mob: &Mob) -> bool {
    mob.temper() == Temper::Timid
}

/// How many cells apart a timid mob keeps from someone it feels this way about.
pub(super) fn keeps_apart(feeling: Feeling) -> i64 {
    match feeling {
        Feeling::None => 0,
        Feeling::Friendly => FRIEND_APART,
        Feeling::Neutral => STRANGER_APART,
        Feeling::Unfriendly => ENEMY_APART,
    }
}

/// A mob fleeing an enemy keeps going until this many cells further than it
/// wants them (mob combat abilities plan PR 11), so it doesn't stop at the
/// edge and turn to flee again the next moment. Friends and strangers are
/// kept only as far as wanted (owner, 2026-11-07).
pub(super) const FLEE_MARGIN: i64 = 3;

/// How many cells apart this mob, timid or not, wants someone: as far as from
/// an enemy while Fear lies on it, nobody at all while only a Calm does.
fn wants_apart(mob: &Mob, spot: &Spot) -> i64 {
    match (mob.frightened(), mob.calmed()) {
        (true, _) => ENEMY_APART,
        (false, true) => 0,
        (false, false) => keeps_apart(mob.feeling_towards(spot)),
    }
}

/// Whether someone is nearer than this mob wants them.
pub(super) fn too_near(mob: &Mob, spot: &Spot) -> bool {
    cells_apart(mob.position, spot.position) < wants_apart(mob, spot)
}

/// Whether one fleeing from someone may stop: once they aren't too near, or
/// from an enemy `FLEE_MARGIN` further.
pub(super) fn far_enough(mob: &Mob, spot: &Spot) -> bool {
    let apart = wants_apart(mob, spot);
    let margin = if apart == ENEMY_APART { FLEE_MARGIN } else { 0 };
    cells_apart(mob.position, spot.position) >= apart + margin
}

/// Who a mob that is keeping away would strike at now, if anyone: the one
/// it is keeping away from, if it is unfriendly to them and hasn't just struck;
/// or the one it is breaking out past, while it has blows left (`breakout`).
/// Whether they are in reach is for the caller.
pub(super) fn strikes_at<'a>(mob: &Mob, spots: &'a [Spot]) -> Option<&'a Spot> {
    let from = match mob.doing {
        Doing::Fleeing {
            from,
            struck: false,
        } => from,
        Doing::Breakout {
            from,
            blows,
            past: None,
        } if blows > 0 => return spots.iter().find(|spot| spot.id == from),
        _ => return None,
    };
    let spot = spots.iter().find(|spot| spot.id == from)?;
    let feeling = mob.feeling_towards(spot);
    (feeling == Feeling::Unfriendly).then_some(spot)
}
