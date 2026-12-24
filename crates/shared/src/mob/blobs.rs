//! Oozes' and slimes' own rules (Bestiary plan PR 15, owner 2026-12-13):
//! splitting when cut, and slimes squeezing under closed doors.
//!
//! - A cut that harms an ooze or slime splits it in two, each a size smaller
//!   with 55% of the Health it had left (a little over half each: cutting
//!   one makes more of it). Stabs and blunt blows never split one, and a Tiny
//!   one never splits further.
//! - A slime, flat as a puddle, passes under closed doors, locked ones too
//!   (`clearance::Footing::Seeps`). An ooze stands too tall and is stopped by
//!   doors as anyone is.

use crate::clearance::Footing;
use crate::combat::{DamageType, Struck};
use crate::creature::{CreatureKind, Size};
use crate::vitals::Points;

/// Each half's share of the Health left, in percent (owner: about 10% more
/// than half).
pub const HALF_HEALTH_PERCENT: u32 = 55;

/// Whether this kind splits when cut.
pub fn splits_when_cut(kind: CreatureKind) -> bool {
    matches!(kind, CreatureKind::Ooze | CreatureKind::Slime)
}

/// The size of each half, if a blow that `struck` a creature of this kind at
/// this size and did `harm` splits it: only a cut that harms, never a stab or
/// a blunt blow, and never a Tiny one. A killing blow is the caller's to
/// leave out: nothing is left to split.
pub fn split_size(
    kind: CreatureKind,
    size: Size,
    struck: Option<Struck>,
    harm: Points,
) -> Option<Size> {
    let cut = struck.is_some_and(|struck| struck.damage == DamageType::Cut);
    (splits_when_cut(kind) && cut && harm != Points::ZERO && size > Size::Tiny)
        .then(|| size.stepped(-1))
}

/// Each half's Health, from the Health left after the cut: 55% of it,
/// rounded to the nearest thousandth once.
pub fn half_health(left: Points) -> Points {
    let share = (u64::from(left.0) * u64::from(HALF_HEALTH_PERCENT) + 50) / 100;
    Points(share as u32)
}

/// What a creature of this kind stands on as it moves: a slime also under
/// closed doors (`Footing::Seeps`), a flyer (`flight::flies`) and a floating
/// eye over water, holes and fences (`Footing::Flies`, Bestiary plan PR 17),
/// a fish (`swim::swims`) only water (`Footing::Aquatic`, PR 19), a swan
/// (`swim::paddles`) walkable ground and deep water (`Footing::Swims`), anyone else
/// walkable ground.
pub fn kind_footing(kind: CreatureKind) -> Footing {
    match kind {
        CreatureKind::Slime => Footing::Seeps,
        CreatureKind::FloatingEye => Footing::Flies,
        kind if crate::flight::flies(kind) => Footing::Flies,
        kind if crate::swim::swims(kind) => Footing::Aquatic,
        kind if crate::swim::paddles(kind) => Footing::Swims,
        _ => Footing::Walks,
    }
}
