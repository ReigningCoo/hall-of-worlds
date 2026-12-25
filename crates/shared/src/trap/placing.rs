//! Traps the generators place (traps plan PR 3): by the kind of poi and who
//! lives there (kobolds the trap-makers, setting the most), on the ground,
//! on walls, doors and chests, some linked into sequences or begun by a
//! tripwire or pressure plate, some with a safety within reach whose lock's
//! key goes to one of the level's mobs. All from the poi's seed: the server
//! keeps what it gives from the level's first use, never sent until known.

mod budget;
mod devices;
mod openings;
mod puzzles;
mod safeties;
mod sequences;
mod spots;

use std::collections::BTreeSet;

pub use budget::{CELLS_PER_TRAP, MOST_TRAPS, TrapSite, base_traps, trap_count};
pub use puzzles::{
    KOBOLD_PUZZLE_PERCENT, LEVITATE_PART_PERCENT, ONE_RIGHT_PERCENT, PUZZLE_FROM_DEPTH,
    PUZZLE_MOST_PERCENT, PUZZLE_PERCENT, PUZZLE_PERCENT_PER_FLOOR, PuzzleFloor,
    THREE_PARTS_PERCENT, TRAPPED_PERCENT, has_puzzles, place_puzzles, puzzle_percent,
};

use super::{SetTrap, Setter, TrapAt, TrapPiece};
use crate::creature::CreatureKind;
use crate::dungeon::Level;
use crate::id::Id;
use crate::rng::Seed;

/// One of the level's mobs, as the placing needs it: kobolds and other
/// trap-setters raise the count, and any reachable one may carry a safety's
/// key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Denizen {
    pub number: u32,
    pub kind: CreatureKind,
    pub at: (i64, i64),
}

/// The level traps are placed on: its cells, where anyone comes onto it
/// (stairs, the way in), what can be reached from there with its locked and
/// secret doors shut (`door::reach_without`), what of that can be reached by
/// someone who has come no further than this level (never only by stairs from
/// beyond it), where safeties' keys go, and whether there is a level below
/// (for trapdoors; pits only where there isn't, or in natural ground).
pub struct TrapGround<'a> {
    pub level: &'a Level,
    pub starts: &'a [(i64, i64)],
    pub reach: &'a BTreeSet<(i64, i64)>,
    pub from_way_in: &'a BTreeSet<(i64, i64)>,
    pub has_below: bool,
}

/// What the placing gives: the traps, triggers first where one begins a
/// sequence, and the safeties' keys to hand out, each a lock's id and the
/// number of the mob to carry it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Placed {
    pub traps: Vec<SetTrap>,
    pub keys: Vec<(Id, u32)>,
}

/// The traps of level `index` of a site of `site` (none in towns, farms,
/// herbalists' huts and oases), the same every time for the same seed but
/// for their ids (`new_id`).
pub fn place_traps(
    seed: Seed,
    (site, index): (TrapSite, u32),
    ground: &TrapGround,
    denizens: &[Denizen],
    new_id: &mut impl FnMut() -> Id,
) -> Placed {
    let seed = seed.derive("traps");
    let roll = |what: &[i64]| {
        let mut at = vec![i64::from(index)];
        at.extend_from_slice(what);
        seed.at(&at)
    };
    let mut placed = Placed::default();
    if base_traps(site).is_none() {
        return placed;
    }
    let count = trap_count(site, ground.level, denizens);
    let makers = budget::makers_present(denizens);
    let natural = ground.level.natural_walls();
    let mut wanted: Vec<(TrapAt, super::Device)> = Vec::new();
    for at in spots::chosen(ground, denizens, count, &roll) {
        let wall = spots::wall_beside(ground.level, at, roll(&[at.0, at.1, 1]));
        let pick = roll(&[at.0, at.1, 2]);
        let device = devices::ground_device(pick, natural, ground.has_below, wall.is_some());
        let cell = (at.0 as i32, at.1 as i32);
        let trap_at = match (device, wall) {
            (super::Device::ArrowTrap, Some(w)) => TrapAt::Wall {
                x: cell.0,
                y: cell.1,
                wall: (w.0 as i32, w.1 as i32),
            },
            _ => TrapAt::Cell {
                x: cell.0,
                y: cell.1,
            },
        };
        wanted.push((trap_at, device));
    }
    wanted.extend(openings::door_traps(ground, makers, &roll));
    wanted.extend(openings::chest_traps(ground, makers, &roll));
    for (at, device) in wanted {
        let (x, y) = at.cell();
        let r = |what: i64| roll(&[i64::from(x), i64::from(y), 10 + what]);
        let quality = devices::quality(r(0), makers);
        let mut trap = SetTrap::new(
            new_id(),
            TrapPiece::Device(device),
            at,
            quality,
            Setter::Site,
        );
        trap.coating = devices::poison(device, r(1), makers);
        if device == super::Device::ArrowTrap {
            trap.arrows = devices::arrows(r(2));
        }
        placed.traps.push(trap);
    }
    sequences::link(&mut placed.traps, &roll);
    sequences::add_triggers(&mut placed.traps, ground, denizens, &roll, new_id);
    let holders: Vec<u32> = (denizens.iter())
        .filter(|denizen| ground.from_way_in.contains(&denizen.at))
        .map(|denizen| denizen.number)
        .collect();
    for trap in &mut placed.traps {
        let key = safeties::add_safety(trap, ground, &holders, &roll, new_id);
        placed.keys.extend(key);
    }
    placed
}

#[cfg(test)]
mod tests;
