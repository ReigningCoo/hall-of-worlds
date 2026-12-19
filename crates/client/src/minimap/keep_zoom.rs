//! The full map remembering its zoom for this play session (owner,
//! 2026-12-19): one for the world map, one for grid maps.

use bevy::prelude::*;

use super::FullMap;
use crate::common::GameView;

/// Notes which kind of map is shown (world or grid) and, while the full map
/// is open, keeps its zoom for that kind, however it was set (the wheel, a
/// pinch, `dev_tools`). If the kind changes under the open map, it takes that
/// kind's kept zoom. `FullMap::set_open` opens at the kept zoom.
pub(super) fn keep_zoom(view: Res<State<GameView>>, mut full: ResMut<FullMap>) {
    let world = *view.get() == GameView::WorldMap;
    if full.open && full.on_world != world {
        full.zoom = full.kept.of(world);
    }
    if full.on_world != world {
        full.on_world = world;
    }
    if full.open && full.kept.of(world) != full.zoom {
        let zoom = full.zoom;
        full.kept.set(world, zoom);
    }
}

#[cfg(test)]
mod tests;
