//! The land a chunk of grass grows on: the climate and low growth at its
//! world map point. In the wilderness a chunk is one point (both 16 cells
//! across, `CHUNK` and `wilderness::SCALE`); any other site stands on one.

use shared::wilderness::SCALE;

use super::CHUNK;
use super::look::Look;
use crate::common::{CurrentDungeon, CurrentWorld, MapPosition};

/// What grows on a chunk's land: grass's look and the low growth, 0 to 1.
#[derive(Clone, Copy, Debug)]
pub(super) struct ChunkLand {
    pub look: Look,
    pub growth: f32,
}

const _: () = assert!(CHUNK == SCALE, "a wilderness chunk is one world map point");

/// The land of chunk `(cx, cy)` on this level; `place` is the site's own
/// point (`WorldReturn`).
pub(super) fn chunk_land(
    world: &CurrentWorld,
    dungeon: &CurrentDungeon,
    place: MapPosition,
    (cx, cy): (i64, i64),
) -> ChunkLand {
    let (x, y) = if dungeon.is_wilderness() {
        (cx.rem_euclid(world.surface.width()), cy)
    } else {
        (place.x, place.y)
    };
    let height = world.surface.sample(x, y).height;
    let climate = world.climate.sample(x, y, height);
    let growth = world.vegetation.cover(x, y, height, climate).growth;
    ChunkLand {
        look: Look::of(climate),
        growth,
    }
}
