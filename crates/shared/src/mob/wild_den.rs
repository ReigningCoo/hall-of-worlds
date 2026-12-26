//! Where in a wilderness block its creatures start: what the block has round
//! it (water, the open sea, roads, open ground), the den a pack or herd
//! gathers round, and the cells its members may start on: open ground for
//! most, water for swimmers (Bestiary plan PR 20: fish, eels and sharks,
//! `shared::swim`), and the water by the bank for swans.

use super::wild::TRIES;
use super::wild_shares::Around;
use crate::clearance::swims_in;
use crate::creature::{CreatureKind, Size};
use crate::dungeon::{Cell, Level};
use crate::livestock::Place;
use crate::swim::{paddles, swims};

/// How far a pack's members start from its den, in cells each way.
pub(super) const SPREAD: i64 = 3;

/// How many cells a fish must be able to swim in for a block to have water
/// enough for a shoal (`Place::Water`).
const SWIM_CELLS: usize = 24;

/// What share of a block must be deep water for it to be the open sea
/// (`Place::Sea`), in percent.
const SEA_PERCENT: usize = 25;

/// Whether a cell is open ground a creature may start on.
pub(super) fn open(level: &Level, x: i64, y: i64) -> bool {
    level.is_walkable(x, y) && matches!(level.cell(x, y), Cell::Ground | Cell::Grass)
}

/// Whether one of `kind` may start on this cell: water for a swimmer (deep
/// water for one of the open sea), else open ground, with more all round for
/// the biggest.
pub(super) fn starts_on(level: &Level, kind: CreatureKind, x: i64, y: i64) -> bool {
    level.contains(x, y)
        && match swims(kind) || paddles(kind) {
            true => swims_in(level, x, y),
            false if kind.def().size == Size::Giant => {
                (-1..=1).all(|dy| (-1..=1).all(|dx| open(level, x + dx, y + dy)))
            }
            false => open(level, x, y),
        }
}

/// Whether a cell is water (the sea, shallows, a river).
fn wet(level: &Level, x: i64, y: i64) -> bool {
    level.contains(x, y) && level.cell(x, y).is_wet()
}

/// What a block's cells have in them that some animals need.
pub(super) fn around(level: &Level) -> Around {
    let (min_x, min_y, width, height) = level.bounds();
    let mut around = Around::default();
    let (mut ground, mut swim, mut deep) = (false, 0, 0);
    for y in min_y..min_y + height {
        for x in min_x..min_x + width {
            around.water |= wet(level, x, y);
            around.people |= level.cell(x, y).is_road();
            ground |= open(level, x, y);
            swim += usize::from(swims_in(level, x, y));
            deep += usize::from(level.cell(x, y).is_deep_water());
        }
    }
    let cells = (width * height).max(1) as usize;
    around.swim = swim >= SWIM_CELLS;
    around.sea = deep * 100 >= cells * SEA_PERCENT;
    around.all_water = !ground && swim > 0;
    around
}

/// Where a herd gathers: open ground, beside water for water birds; water for
/// swimmers, deep water for those of the open sea.
pub(super) fn den(
    level: &Level,
    kind: CreatureKind,
    place: Place,
    roll: &impl Fn(i64) -> u64,
) -> Option<(i64, i64)> {
    let (min_x, min_y, width, height) = level.bounds();
    if swims(kind) || paddles(kind) {
        return water_den(level, kind, place, roll);
    }
    let by_water = |x: i64, y: i64| {
        (-SPREAD..=SPREAD).any(|dy| (-SPREAD..=SPREAD).any(|dx| wet(level, x + dx, y + dy)))
    };
    (0..TRIES).find_map(|attempt| {
        let x = min_x + (roll(2 + attempt * 2) % width as u64) as i64;
        let y = min_y + (roll(3 + attempt * 2) % height as u64) as i64;
        let suits = !matches!(place, Place::ByWater | Place::RemoteWater) || by_water(x, y);
        (starts_on(level, kind, x, y) && suits).then_some((x, y))
    })
}

/// A swimmer's den: one of the cells it may swim in (deep water for one of
/// the open sea, near the bank for swans), picked among them all, as a river
/// may be only a thread across the block.
fn water_den(
    level: &Level,
    kind: CreatureKind,
    place: Place,
    roll: &impl Fn(i64) -> u64,
) -> Option<(i64, i64)> {
    let (min_x, min_y, width, height) = level.bounds();
    let cells: Vec<(i64, i64)> = (min_y..min_y + height)
        .flat_map(|y| (min_x..min_x + width).map(move |x| (x, y)))
        .filter(|&(x, y)| starts_on(level, kind, x, y))
        .filter(|&(x, y)| !paddles(kind) || by_the_bank(level, x, y))
        .filter(|&(x, y)| place != Place::Sea || level.cell(x, y).is_deep_water())
        .collect();
    (!cells.is_empty()).then(|| cells[(roll(2) % cells.len() as u64) as usize])
}

/// Whether open ground is within a pack's spread of this cell.
fn by_the_bank(level: &Level, x: i64, y: i64) -> bool {
    (-SPREAD..=SPREAD).any(|dy| (-SPREAD..=SPREAD).any(|dx| open(level, x + dx, y + dy)))
}
