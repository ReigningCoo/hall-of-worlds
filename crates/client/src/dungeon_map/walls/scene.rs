//! What building a cell's meshes needs to know.

use super::super::{CELL_SIZE, cell_centre, cell_of, drawn_cells};
use crate::common::{DrawOrigin, DrawnGround};
use bevy::prelude::*;
use shared::dungeon::{Cell, Level, Sight};
use shared::site::{BuildingLook, FieldLook, WallLook};
use std::collections::{BTreeMap, BTreeSet};

use super::super::mesh::{LightGrid, View};
use super::super::theme::Shape;

/// What is needed to draw any wall, door or window of a level.
pub struct Scene<'a> {
    pub level: &'a Level,
    pub views: &'a [View],
    pub sight: &'a Sight,
    pub light: &'a LightGrid,
    pub camera: Vec3,
    pub shape: Shape,
    /// A town's buildings.
    pub buildings: &'a [BuildingLook],
    /// Which of them (by `id`) have their lights on.
    pub lit_buildings: &'a BTreeSet<u16>,
    /// A farm's fields.
    pub fields: &'a [FieldLook],
    /// Walls round the level's buildings (`rampart`).
    pub walls: &'a [WallLook],
    /// Whether the level is the wilderness.
    pub wilderness: bool,
    /// The ground's shape (none in tests: flat).
    pub heights: Option<&'a DrawnGround>,
    /// The cell drawn at the origin (`DrawnGround::origin`): every place is
    /// drawn from it.
    pub origin: DrawOrigin,
    /// Door leaves part way through a swing, by cell (`door_swing`); the rest
    /// are drawn as they hang.
    pub leaves: &'a BTreeMap<(i64, i64), super::LeafPose>,
    /// Whether the floors below are drawn under this one (`other_floors`), so
    /// holes show them rather than a black base.
    pub open_below: bool,
    /// What stands on the level's walls: battlements go only where nothing
    /// does (`battlements`).
    pub above: Above<'a>,
    /// Whether this is built to throw shadows (`mesh::Casting`), not to be
    /// drawn: every side of a town's buildings, wherever the camera is.
    pub casting: bool,
}

/// The floor above a level, as far as it matters to the tops of its walls.
#[derive(Clone, Copy)]
pub enum Above<'a> {
    /// None: the top storey, or not a building.
    Nothing,
    /// There is one, but the client doesn't have it.
    Unknown,
    /// This one, as the client has it (cells it doesn't know are walls).
    Floor(&'a Level),
}

impl Above<'_> {
    /// Whether nothing stands on `(x, y)`: no floor above, or open air there.
    pub fn is_open(&self, x: i64, y: i64) -> bool {
        match self {
            Self::Nothing => true,
            Self::Unknown => false,
            Self::Floor(level) => !level.contains(x, y) || level.cell(x, y) == Cell::Air,
        }
    }
}

impl Scene<'_> {
    /// How high a cell's middle is drawn, in world units: 0 on flat ground.
    pub fn ground(&self, x: i64, y: i64) -> f32 {
        self.heights
            .map_or(0.0, |heights| heights.drawn(x, y) * CELL_SIZE)
    }

    /// How high the ground is under a drawn place, in world units.
    pub fn surface(&self, at: Vec3) -> f32 {
        self.heights.map_or(0.0, |heights| {
            let drawn = drawn_cells(at);
            heights.height_at(drawn.x, drawn.y) * CELL_SIZE
        })
    }

    /// A cell's middle as drawn at height 0, in world units.
    pub fn centre(&self, x: i64, y: i64) -> Vec3 {
        cell_centre(self.origin, x, y)
    }

    /// The cell a drawn place is in.
    pub fn cell_of(&self, at: Vec3) -> (i64, i64) {
        cell_of(self.origin, at)
    }
}
