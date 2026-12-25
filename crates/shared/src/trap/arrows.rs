//! An arrow trap's shots (traps plan PR 8): a volley of its arrows each time
//! it goes off, loosed by its spring from where it is set (a wall's face, a
//! door's or chest's lock) at whoever set it off, spread a little, and
//! hitting the first creature in the way as any shot does. Numbers are
//! Claude's first guesses, for the owner to check in play.

use super::{SetTrap, TrapAt};
use crate::facing::Heading;
use crate::ranged::{AmmoForm, Loosed, deviate, sprung_shot};
use crate::rng::Seed;
use crate::spot::{CELL_SPAN, Spot};

/// Arrows loosed each time it goes off (fewer once fewer are left).
pub const ARROW_VOLLEY: u8 = 3;
/// Its spring's energy, in millijoules: about a light crossbow's.
pub const ARROW_TRAP_MJ: u64 = 40_000;
/// How far either way an arrow may stray, in heading steps.
pub const ARROW_SPREAD: u64 = 12;

/// Where its arrows leave from: a wall trap's from its wall's face beside the
/// cell in front, the others from their own cell's middle.
pub fn arrow_from(at: TrapAt) -> Spot {
    let (x, y) = at.cell();
    let middle = Spot::middle_of((i64::from(x), i64::from(y)));
    match at {
        TrapAt::Wall { wall, .. } => {
            // Just short of the face, so the flight starts in the open.
            let reach = CELL_SPAN / 2 - CELL_SPAN / 12;
            let (dx, dy) = (i64::from(wall.0 - x), i64::from(wall.1 - y));
            middle.offset(dx * reach, dy * reach)
        }
        _ => middle,
    }
}

/// A spot straight ahead of a wall trap, out over the cell in front and on
/// past it: where it shoots with nobody to aim at. None for the others,
/// which face no way.
pub fn arrow_ahead(at: TrapAt) -> Option<Spot> {
    let TrapAt::Wall { x, y, wall } = at else {
        return None;
    };
    let middle = Spot::middle_of((i64::from(x), i64::from(y)));
    let (dx, dy) = (i64::from(x - wall.0), i64::from(y - wall.1));
    Some(middle.offset(dx * CELL_SPAN, dy * CELL_SPAN))
}

/// How many arrows go now: a volley, or what is left.
pub fn volley(trap: &SetTrap) -> u8 {
    trap.arrows.min(ARROW_VOLLEY)
}

/// Arrow `number` of a volley loosed at `now_ms` from `from` at `target`:
/// its way (spread from the aim) and what it carries, `None` if the target
/// stands where it leaves from.
pub fn arrow_shot(
    trap: &SetTrap,
    ammo: &AmmoForm,
    (from, target): (Spot, Spot),
    (now_ms, number): (u64, u8),
) -> Option<(Heading, Loosed)> {
    let aimed = Heading::towards(from, target)?;
    let (a, b) = trap.id.0.as_u64_pair();
    let seed = Seed::new(now_ms)
        .derive("arrow trap")
        .at(&[a as i64, b as i64, i64::from(number)]);
    let heading = deviate(aimed, ARROW_SPREAD, &mut Seed::new(seed).rng());
    Some((heading, sprung_shot(ammo, trap.quality, ARROW_TRAP_MJ)))
}
