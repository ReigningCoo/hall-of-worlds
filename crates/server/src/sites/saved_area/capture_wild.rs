//! Capturing a square of the wilderness round the player as a Saved Area
//! (saved areas plan PR 3): one level, its slopes kept as the client draws
//! them, the things lying in it and the wild mobs about, and a staircase up
//! to the world map where the player stands.

use shared::rng::Seed;
use shared::saved_area::{DEFAULT_SQUARE, SQUARE_SIZES, SavedArea};
use shared::site::DEV_AREA_KIND;

use super::moved::{merge, moved};
use super::things::things_of;
use crate::ServerWorld;
use crate::sites::Mirror;
use crate::sites::wild::{square_bounds, wild_square};
use crate::storage::SiteId;

/// The square `size` cells across (0 for `DEFAULT_SQUARE`) round a player
/// in the wilderness at `at`, in their live area `wild_area`, as a Saved
/// Area named `name`; or why not (a size out of `SQUARE_SIZES`).
pub(super) fn capture_wild(
    world: &mut ServerWorld,
    (at, wild_area): ((i64, i64), u32),
    name: &str,
    size: u16,
) -> Result<SavedArea, String> {
    let size = if size == 0 { DEFAULT_SQUARE } else { size };
    if !SQUARE_SIZES.contains(&size) {
        let (least, most) = (SQUARE_SIZES.start(), SQUARE_SIZES.end());
        return Err(format!(
            "a square of {size} cells: from {least} to {most} only"
        ));
    }
    let square = wild_square(world, at, i64::from(size));
    let bounds = square_bounds(at, i64::from(size));
    let mut level = square.level;
    level.things = wild_things(world, bounds, &square.mirrors);
    level.things.doors = square.doors;
    let inside = |(x, y): (i64, i64)| covers(bounds, x, y);
    level.mobs = (world.area_mobs((SiteId::Wilderness, wild_area)).into_iter())
        .filter(|mob| inside(mob.spot().cell()))
        .collect();
    let mut area = SavedArea::new(name, DEV_AREA_KIND);
    area.source = format!("Wilderness, {size} × {size} cells round {at:?}");
    area.seed = Seed::new(0).at(&[at.0, at.1]);
    area.levels.push(level);
    Ok(area)
}

/// What lies in the square `bounds`: the wilderness's own (kept round the
/// planet) and its pois' first levels' (kept in their sites' cells), moved
/// into the square's cells.
fn wild_things(
    world: &mut ServerWorld,
    bounds: (i64, i64, i64, i64),
    mirrors: &[Mirror],
) -> shared::saved_area::SavedThings {
    let width = world.wilderness.wild.width();
    let mut things = Default::default();
    if let Some(save) = world.site(SiteId::Wilderness).levels.get(&0) {
        let (min_x, ..) = bounds;
        // A cell round the planet, wherever it is kept, at its place here.
        let round = |(x, y): (i64, i64)| {
            let x = min_x + (x - min_x).rem_euclid(width);
            covers(bounds, x, y).then_some((x, y))
        };
        merge(&mut things, moved(things_of(save), round));
    }
    for mirror in mirrors {
        let Some(save) = world.site(mirror.id).levels.get(&mirror.index) else {
            continue;
        };
        let (dx, dy) = mirror.offset;
        let here = |(x, y): (i64, i64)| {
            let (x, y) = (x - dx, y - dy);
            (covers(mirror.bounds, x, y) && covers(bounds, x, y)).then_some((x, y))
        };
        merge(&mut things, moved(things_of(save), here));
    }
    things
}

fn covers((min_x, min_y, width, height): (i64, i64, i64, i64), x: i64, y: i64) -> bool {
    (min_x..min_x + width).contains(&x) && (min_y..min_y + height).contains(&y)
}
