//! What throws a wall's shadow (`sun_shadows::standing`): the wall whole and
//! full height from every side, whatever the camera shows or cuts down of it,
//! with its doors' and windows' holes and its battlements.

use bevy::prelude::*;
use shared::dungeon::Cell;

use super::super::WALL_HEIGHT;
use super::super::rampart;
use super::super::theme::Shape;
use super::battlements::battlements;
use super::{
    HALF_CELL, Layer, Layers, OPENING_HALF, Opening, Scene, Tile, WALL_HALF, units_to_size,
};

/// The wall at `(x, y)`: its two bars (as `Level::wall_bars`, but for where a
/// wall round a site meets it) and its battlements.
pub fn cast_wall(layers: &mut Layers, scene: &Scene, (x, y): (i64, i64)) {
    let Some(shape) = scene.level.wall_shape(x, y) else {
        return;
    };
    let shape = rampart::without_ramparts(scene.walls, scene.level, (x, y), shape);
    let joins = [shape.north, shape.east, shape.south, shape.west];
    let [north, east, south, west] = shape.reach().map(units_to_size);
    let tile = Tile::new(scene, (x, y), joins);
    let bar = |low: Vec2, high: Vec2| {
        let at = |corner: Vec2, up: f32| tile.centre + Vec3::new(corner.x, up, corner.y);
        (at(low, 0.0), at(high, WALL_HEIGHT))
    };
    let bars = [
        bar(Vec2::new(-west, -WALL_HALF), Vec2::new(east, WALL_HALF)),
        bar(Vec2::new(-WALL_HALF, -north), Vec2::new(WALL_HALF, south)),
    ];
    for corners in bars {
        tile.wall_box(layers, Layer::Solid, corners);
    }
    tile.cast_battlements(layers);
}

/// The door or window at `(x, y)`: the wall round its hole, and a door's leaf
/// as it hangs.
pub fn cast_opening(layers: &mut Layers, scene: &Scene, (x, y): (i64, i64)) {
    let east_west = scene.level.opening_runs_east_west(x, y);
    let tile = Tile::new(
        scene,
        (x, y),
        [!east_west, east_west, !east_west, east_west],
    );
    let (along, out) = match east_west {
        true => (Vec3::X, Vec3::Z),
        false => (Vec3::Z, Vec3::X),
    };
    let cell = scene.level.cell(x, y);
    // Its curves make no difference to a shadow.
    let opening = Opening {
        along,
        out,
        window: cell == Cell::Window,
        shape: Shape::Built,
    };
    let part = |(from, to): (f32, f32), (low, high): (f32, f32)| {
        let across = out * WALL_HALF;
        let a = tile.centre + along * from - across + Vec3::Y * low;
        let b = tile.centre + along * to + across + Vec3::Y * high;
        (a, b)
    };
    let hole = (-OPENING_HALF, OPENING_HALF);
    let mut parts = vec![
        part((-HALF_CELL, -OPENING_HALF), (0.0, WALL_HEIGHT)),
        part((OPENING_HALF, HALF_CELL), (0.0, WALL_HEIGHT)),
        part(hole, (opening.top(0.0), WALL_HEIGHT)),
    ];
    if opening.window {
        parts.push(part(hole, (0.0, opening.bottom())));
    }
    for corners in parts {
        tile.wall_box(layers, Layer::Solid, corners);
    }
    if matches!(cell, Cell::Door | Cell::SecretDoor) {
        tile.door_leaf(layers, Layer::Solid, &opening);
    }
    tile.cast_battlements(layers);
}

impl Tile<'_> {
    fn cast_battlements(&self, layers: &mut Layers) {
        for parapet in battlements(self, (self.x, self.y)) {
            for corners in parapet.boxes() {
                self.wall_box(layers, Layer::Solid, corners);
            }
        }
    }
}
