//! A level's things moved onto another map's cells, keeping only those that
//! land on it: how a wilderness square gathers what its own save and its
//! pois' sites keep, each in their own cells.

use std::collections::BTreeMap;

use shared::saved_area::SavedThings;
use shared::spot::{CELL_SPAN, Spot};
use shared::trap::{SetTrap, TrapAt};

/// `things` with every cell put through `to` (`None`: not on the map, left
/// out). Bags move with their cells; traps keep their safety and puzzle
/// parts on the same level moved with them, and lose any on another level.
pub(super) fn moved(
    things: SavedThings,
    to: impl Fn((i64, i64)) -> Option<(i64, i64)>,
) -> SavedThings {
    SavedThings {
        ground: (things.ground.into_iter())
            .filter_map(|(spot, bag)| moved_spot(spot, &to).map(|spot| (spot, bag)))
            .collect(),
        doors: moved_map(things.doors, &to),
        traps: (things.traps.into_iter())
            .filter_map(|trap| moved_trap(trap, &to))
            .collect(),
        benches: moved_map(things.benches, &to),
        racks: moved_map(things.racks, &to),
        bottle_racks: moved_map(things.bottle_racks, &to),
        bars: moved_map(things.bars, &to),
        fireplaces: moved_map(things.fireplaces, &to),
        stores: moved_map(things.stores, &to),
        made_benches: Vec::new(),
        campfires: moved_map(things.campfires, &to),
        plants_picked: moved_map(things.plants_picked, &to),
        trees: moved_map(things.trees, &to),
    }
}

/// Adds `more` to `things` (the later wins where both have a cell).
pub(super) fn merge(things: &mut SavedThings, more: SavedThings) {
    things.ground.extend(more.ground);
    things.doors.extend(more.doors);
    things.traps.extend(more.traps);
    things.benches.extend(more.benches);
    things.racks.extend(more.racks);
    things.bottle_racks.extend(more.bottle_racks);
    things.bars.extend(more.bars);
    things.fireplaces.extend(more.fireplaces);
    things.stores.extend(more.stores);
    things.campfires.extend(more.campfires);
    things.plants_picked.extend(more.plants_picked);
    things.trees.extend(more.trees);
}

fn moved_map<V>(
    map: BTreeMap<(i64, i64), V>,
    to: &impl Fn((i64, i64)) -> Option<(i64, i64)>,
) -> BTreeMap<(i64, i64), V> {
    (map.into_iter())
        .filter_map(|(at, value)| to(at).map(|at| (at, value)))
        .collect()
}

fn moved_spot(spot: Spot, to: &impl Fn((i64, i64)) -> Option<(i64, i64)>) -> Option<Spot> {
    let (x, y) = spot.cell();
    let (to_x, to_y) = to((x, y))?;
    Some(spot.offset((to_x - x) * CELL_SPAN, (to_y - y) * CELL_SPAN))
}

fn moved_trap(
    mut trap: SetTrap,
    to: &impl Fn((i64, i64)) -> Option<(i64, i64)>,
) -> Option<SetTrap> {
    let (x, y) = trap.at.cell();
    let (to_x, to_y) = to((i64::from(x), i64::from(y)))?;
    let (dx, dy) = ((to_x - i64::from(x)) as i32, (to_y - i64::from(y)) as i32);
    let by = |(x, y): (i32, i32)| (x + dx, y + dy);
    trap.at = match trap.at {
        TrapAt::Cell { x, y } => TrapAt::Cell {
            x: x + dx,
            y: y + dy,
        },
        TrapAt::Wall { x, y, wall } => TrapAt::Wall {
            x: x + dx,
            y: y + dy,
            wall: by(wall),
        },
        TrapAt::Door { x, y } => TrapAt::Door {
            x: x + dx,
            y: y + dy,
        },
        TrapAt::Chest { x, y } => TrapAt::Chest {
            x: x + dx,
            y: y + dy,
        },
    };
    if let Some(safety) = &mut trap.safety {
        safety.at = by(safety.at);
    }
    if let Some(puzzle) = &mut trap.puzzle {
        if puzzle.parts.iter().any(|part| part.at.level != 0) {
            trap.puzzle = None;
            trap.safety = None;
        } else {
            for part in &mut puzzle.parts {
                part.at.cell = by(part.at.cell);
                part.at.wall = part.at.wall.map(by);
            }
        }
    }
    Some(trap)
}
