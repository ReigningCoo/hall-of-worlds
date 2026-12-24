//! A live area's ground (`entities::wild`): the level its mobs find their way
//! on, made as a visit's window is, over as many blocks as it needs.

use shared::dungeon::Level;
use shared::movement::{FlatGround, WildHeights};
use shared::relief::Relief;

use super::window::window_of;
use crate::ServerWorld;
use crate::sites::Mirror;

/// How many blocks a window takes in each side of its player's own.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Sides {
    pub(crate) west: i64,
    pub(crate) north: i64,
    pub(crate) east: i64,
    pub(crate) south: i64,
}

impl From<i64> for Sides {
    /// As many every side.
    fn from(blocks: i64) -> Self {
        Self {
            west: blocks,
            north: blocks,
            east: blocks,
            south: blocks,
        }
    }
}

/// A live area's ground: its level, for its mobs to find their way on, its
/// shape, and the sites set into it.
pub(crate) struct AreaGround {
    pub(crate) level: Level,
    pub(crate) relief: Relief,
    pub(crate) mirrors: Vec<Mirror>,
}

/// The cells of the block a player at `(x, y)` is in and those `sides` of it,
/// in their frame, and the ground's shape (as the client draws it:
/// `relief::Relief::of_land` with the cutouts' flats and stairs).
pub(crate) fn area_level(
    world: &mut ServerWorld,
    at: (i64, i64),
    sides: impl Into<Sides>,
) -> AreaGround {
    let window = window_of(world, at, sides);
    let flats: Vec<FlatGround> = (window.cutouts.iter())
        .flat_map(|set_in| set_in.flats.iter().copied())
        .collect();
    let stairs: Vec<_> = window.stairs.iter().map(|s| (s.x, s.y)).collect();
    let level = window.level.level;
    let bounds = level.bounds();
    let heights = WildHeights::new(&world.ground, bounds).with_flats(&flats, &level);
    let relief = Relief::of_land(&heights, bounds, (0, 0), &stairs);
    AreaGround {
        level,
        relief,
        mirrors: window.mirrors,
    }
}
