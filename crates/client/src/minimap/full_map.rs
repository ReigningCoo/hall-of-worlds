//! The full map: whether it is open, where it is dragged to and its zoom.

use bevy::prelude::*;

use super::OPENING_ZOOM;

/// The full map: whether it is open, where it has been dragged to, and how
/// far it is zoomed in.
#[derive(Resource)]
pub struct FullMap {
    pub open: bool,
    /// The grid position in its middle; `None` follows the player.
    pub centre: Option<(f64, f64)>,
    /// Its scale against the minimap's.
    pub zoom: f32,
    /// The zoom it was last at on each kind of map, for this play session
    /// (`keep_zoom`).
    pub(super) kept: KeptZoom,
    /// Whether the kind of map last seen is the world map (`keep_zoom`).
    pub(super) on_world: bool,
    /// Where the cursor was last frame, while dragging.
    pub(super) drag_from: Option<Vec2>,
    /// The floor just changed to, keeping the map's offset from the player
    /// even if nothing known shows there.
    pub(super) kept_on: Option<u32>,
    /// Where a left press on the picture began, and whether it has moved far
    /// enough to be a drag rather than a click.
    pub(super) press: Option<(Vec2, bool)>,
    /// A click on the picture `take_input` noticed, for `report_click`.
    pub(super) clicked: Option<Vec2>,
}

/// The zoom the full map was last at: one for the world map, one for grid
/// maps (sites, the wilderness, the Hall, the inn).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct KeptZoom {
    pub(super) world: f32,
    pub(super) grid: f32,
}

impl Default for KeptZoom {
    fn default() -> Self {
        Self {
            world: OPENING_ZOOM,
            grid: OPENING_ZOOM,
        }
    }
}

impl KeptZoom {
    pub(super) fn of(&self, world: bool) -> f32 {
        if world { self.world } else { self.grid }
    }

    pub(super) fn set(&mut self, world: bool, zoom: f32) {
        if world {
            self.world = zoom;
        } else {
            self.grid = zoom;
        }
    }
}

impl Default for FullMap {
    fn default() -> Self {
        Self {
            open: false,
            centre: None,
            zoom: OPENING_ZOOM,
            kept: KeptZoom::default(),
            on_world: false,
            drag_from: None,
            kept_on: None,
            press: None,
            clicked: None,
        }
    }
}

impl FullMap {
    /// Opens (or closes) it on the player, at the zoom it was last at on this
    /// kind of map.
    pub(super) fn set_open(&mut self, open: bool) {
        let (kept, on_world) = (self.kept, self.on_world);
        *self = Self {
            open,
            zoom: kept.of(on_world),
            kept,
            on_world,
            ..default()
        };
    }
}
