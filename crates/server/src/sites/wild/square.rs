//! A square of the wilderness as a Saved Area's level (saved areas plan PR
//! 3): cut from a window made round it, with its ground's heights as the
//! client draws them there and the doors as they are now.

use std::collections::BTreeMap;

use shared::door::Door;
use shared::movement::{FlatGround, WildHeights};
use shared::relief::Relief;
use shared::saved_area::SavedLevel;
use shared::site::{Exit, SiteLevel, Stairs, StairsDirection, TownBuilding};
use shared::wilderness::BLOCK_SIZE;

use super::window::window_of;
use crate::ServerWorld;
use crate::sites::Mirror;

/// How good a town's building in a square is, and its trades: its own are
/// the site's, not kept in the window.
const BUILDING_QUALITY: u16 = 500;
const BUILDING_TRADES: u32 = 10;

/// A square of the wilderness, in the player's frame.
pub(crate) struct WildSquare {
    /// Its cells and what grows and stands there, with a staircase up to
    /// the world map at its middle (the player's cell), cleared round.
    pub(crate) level: SavedLevel,
    /// Its doors as they are now, by cell.
    pub(crate) doors: BTreeMap<(i64, i64), Door>,
    /// The pois' first levels set into it: where their own things are kept.
    pub(crate) mirrors: Vec<Mirror>,
}

/// The cells of a square `size` cells across round `at`.
pub(crate) fn square_bounds((x, y): (i64, i64), size: i64) -> (i64, i64, i64, i64) {
    (x - size / 2, y - size / 2, size, size)
}

/// The square `size` cells across round a player at `at` (the stairs).
pub(crate) fn wild_square(world: &mut ServerWorld, at: (i64, i64), size: i64) -> WildSquare {
    let bounds = square_bounds(at, size);
    let blocks = size / 2 / BLOCK_SIZE + 1;
    let window = window_of(world, at, blocks);
    let flats: Vec<FlatGround> = (window.cutouts.iter())
        .flat_map(|set_in| set_in.flats.iter().copied())
        .collect();
    let heights = WildHeights::new(&world.ground, bounds).with_flats(&flats, &window.level.level);
    let relief = Relief::of_land(&heights, bounds, (0, 0), &[at]);
    let site_level = SiteLevel {
        level: window.level.level,
        // A cutout's ways into its site lead nowhere here: the only way is
        // the one at the player's cell.
        stairs: vec![Stairs {
            x: at.0,
            y: at.1,
            direction: StairsDirection::Up,
            to: Exit::WorldMap,
        }],
        entrance: Some(at),
        buildings: (window.buildings.into_iter())
            .map(|look| TownBuilding {
                look,
                quality: BUILDING_QUALITY,
                trades: BUILDING_TRADES,
            })
            .collect(),
        fields: window.fields,
        walls: window.walls,
    };
    let mut level = SavedLevel::from_site_level(&site_level, None).cropped(bounds, Some(&relief));
    level.clear_round(at);
    let inside = |&(x, y): &(i64, i64)| {
        let (min_x, min_y, width, height) = bounds;
        (min_x..min_x + width).contains(&x) && (min_y..min_y + height).contains(&y)
    };
    let doors = (window.doors.iter())
        .filter(|(at, _)| inside(at))
        .map(|(&at, door)| (at, door.door))
        .collect();
    WildSquare {
        level,
        doors,
        mirrors: window.mirrors,
    }
}
