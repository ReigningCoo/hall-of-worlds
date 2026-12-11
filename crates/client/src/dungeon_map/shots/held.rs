//! A net or lasso holding someone (ranged weapons plan PR 7), drawn lying
//! over them at about their middle; and where the creatures concerned are,
//! for that and for lines (`lines.rs`): others by id, anyone else being the
//! player.

use bevy::ecs::system::SystemParam;
use bevy::math::DVec2;
use bevy::prelude::*;
use shared::id::Id;

use super::super::CELL_SIZE;
use crate::common::{DrawnGround, Other, SmoothPosition};
use crate::player::Player;

/// How high over the ground a held one's net or lasso is drawn, in cells.
const HELD_HEIGHT: f32 = 0.35;

/// Where creatures on the level stand now.
#[derive(SystemParam)]
pub(crate) struct Creatures<'w, 's> {
    others: Query<'w, 's, (&'static Other, &'static SmoothPosition)>,
    player: Query<'w, 's, &'static SmoothPosition, With<Player>>,
}

impl Creatures<'_, '_> {
    /// Where `id` stands, in the level's cells: another creature, or else
    /// the player.
    pub(super) fn at(&self, id: Id) -> Option<DVec2> {
        let other = self.others.iter().find(|(other, _)| other.id == id);
        let at = match other {
            Some((_, at)) => at,
            None => self.player.single().ok()?,
        };
        Some(DVec2::new(at.x, at.y))
    }
}

/// The world place drawn `at` cells from the origin (`DrawnGround::origin`),
/// `height` cells over the ground.
pub(super) fn over_ground(ground: &DrawnGround, at: Vec2, height: f32) -> Vec3 {
    Vec3::new(at.x, ground.height_at(at.x, at.y) + height, at.y) * CELL_SIZE
}

/// A held one's net or lasso over someone at `at` (in the level's cells):
/// lying flat.
pub(super) fn placed_on(at: DVec2, ground: &DrawnGround) -> Transform {
    let drawn = ground.origin.cells(at.x, at.y);
    Transform::from_translation(over_ground(ground, drawn, HELD_HEIGHT))
        .with_rotation(Quat::from_rotation_arc(Vec3::Y, Vec3::X))
}
