//! Where a sound made on the level is heard from: quieter further from the
//! player, and from the side of the screen it is on.

use bevy::prelude::*;

/// How far, in cells, a sound made on the level can be heard at all.
pub(super) const REACH: f32 = 30.0;

/// How loud a sound `distance` cells away plays, as a share: full where the
/// player stands, falling away to nothing at `REACH`.
pub(super) fn distance_gain(distance: f32) -> f32 {
    let left = (1.0 - distance / REACH).clamp(0.0, 1.0);
    left * left
}

/// Where to put a sound for the listener (who stands at the origin facing
/// up the screen, ears along `x`): one unit away in the direction it is on
/// the screen, so Bevy pans it without quietening it further. `offset` is
/// the sound's place less the player's, in cells (`x` east, `y` south);
/// `turn` is `common::ViewTurn`'s.
pub(super) fn heard_from(offset: Vec2, turn: f32) -> Vec3 {
    let (sin, cos) = turn.sin_cos();
    let right = offset.x * cos + offset.y * sin;
    let up = offset.x * sin - offset.y * cos;
    let on_screen = Vec2::new(right, up);
    match on_screen.length() > 0.01 {
        true => {
            let way = on_screen.normalize();
            Vec3::new(way.x, 0.0, -way.y)
        }
        false => Vec3::NEG_Z,
    }
}
