//! A net or lasso holding someone (ranged weapons plan PR 7), drawn lying
//! over them at about their middle; and where the creatures concerned are,
//! for that and for lines (`lines.rs`): others by id, the player by theirs
//! once it is learnt (`Shots::own`); one out of sight is nowhere.

use bevy::ecs::system::SystemParam;
use bevy::math::DVec2;
use bevy::prelude::*;
use shared::id::Id;
use shared::spot::{CELL_SPAN, Spot};

use super::super::CELL_SIZE;
use crate::common::{DrawnGround, Other, SmoothPosition};
use crate::player::Player;

/// How high over the ground a held one's net or lasso is drawn, in cells.
const HELD_HEIGHT: f32 = 0.35;

/// How far from the player their own shot may leave, in cells: they may have
/// moved on a little since.
const OWN_SHOT: f64 = 1.5;

/// Where creatures on the level stand now.
#[derive(SystemParam)]
pub(crate) struct Creatures<'w, 's> {
    others: Query<'w, 's, (&'static Other, &'static SmoothPosition)>,
    player: Query<'w, 's, &'static SmoothPosition, With<Player>>,
}

impl Creatures<'_, '_> {
    /// Where `id` stands, in the level's cells: another creature in sight, or
    /// the player, whose id is `own`.
    pub(super) fn at(&self, id: Id, own: Option<Id>) -> Option<DVec2> {
        let other = self.others.iter().find(|(other, _)| other.id == id);
        let at = match other {
            Some((_, at)) => at,
            None if own == Some(id) => self.player.single().ok()?,
            None => return None,
        };
        Some(DVec2::new(at.x, at.y))
    }

    /// Whether a shot of `shooter`'s leaving from `from` is the player's own:
    /// nobody else in sight has that id, and they stand there.
    pub(super) fn is_players(&self, shooter: Id, from: Spot) -> bool {
        let Ok(at) = self.player.single() else {
            return false;
        };
        let span = CELL_SPAN as f64;
        let from = DVec2::new(from.x as f64, from.y as f64) / span;
        let near = from.distance(DVec2::new(at.x, at.y)) <= OWN_SHOT;
        near && !self.others.iter().any(|(other, _)| other.id == shooter)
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
