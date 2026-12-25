//! Walls between the camera and what is seen (owner, 2026-11-09): solid, in
//! place of half see-through, and cut down to a stub near the player, so the
//! player is never hidden and what is further away is seen through them only
//! as the x-ray shows it (`view3d`).

use bevy::prelude::*;

use super::super::WALL_HEIGHT;
use super::super::walls::Layers;
use super::Marks;

/// How far from the player (in cells, measured between middles) walls in the
/// way are cut down to `STUB_HEIGHT`, and how far they then rise to their
/// full height, so walls don't jump from one to the other as the player walks.
const CUT_NEAR: f32 = 2.5;
const CUT_FAR: f32 = 4.0;

/// Walls are cut only in a cone from the player towards the camera (owner,
/// 2026-12-11: about 60°, to allow for the camera's angle): this far off the
/// line to the camera, in degrees, they are cut, and they rise to full height
/// by `CONE_FAR`, so turning the camera doesn't make them jump.
const CONE_NEAR: f32 = 30.0;
const CONE_FAR: f32 = 40.0;

/// How high a wall cut down stands.
const STUB_HEIGHT: f32 = WALL_HEIGHT * 0.25;

/// How high a wall in the way stands at `cell`, or `None` at its full height.
/// `toward_camera` is the way from the player to the camera along the ground,
/// in cells (east, south); zero when the camera is straight overhead, which
/// leaves only the distance to decide.
pub(super) fn cut_height(player: (i64, i64), cell: (i64, i64), toward_camera: Vec2) -> Option<f32> {
    let offset = Vec2::new((cell.0 - player.0) as f32, (cell.1 - player.1) as f32);
    let distance = offset.length();
    let off_line = match (offset.try_normalize(), toward_camera.try_normalize()) {
        (Some(offset), Some(toward)) => offset.dot(toward).clamp(-1.0, 1.0).acos().to_degrees(),
        _ => 0.0,
    };
    if distance >= CUT_FAR || off_line >= CONE_FAR {
        return None;
    }
    let rise =
        rise_between(distance, CUT_NEAR, CUT_FAR).max(rise_between(off_line, CONE_NEAR, CONE_FAR));
    // Eased, so the slope is gentle at both ends.
    let eased = rise * rise * (3.0 - 2.0 * rise);
    Some(STUB_HEIGHT + (WALL_HEIGHT - STUB_HEIGHT) * eased)
}

/// 0 at or below `near`, 1 at or above `far`, in a straight line between.
fn rise_between(value: f32, near: f32, far: f32) -> f32 {
    ((value - near) / (far - near)).clamp(0.0, 1.0)
}

/// After a wall, door or window's cell is built: whatever of it went into the
/// see-through layer since `see_through` (`sizes`) is a side seen from behind,
/// so the wall stands in the way. That goes into the same surface's solid mesh
/// (a frame keeps its timber), facing the camera, and the whole cell (since
/// `marks`) is cut down if it is near the player.
pub(super) fn settle_in_the_way(
    layers: &mut Layers,
    marks: &Marks,
    see_through: &[(usize, usize)],
    camera: Vec3,
    cut: Option<f32>,
) {
    let Layers {
        solid,
        stairs_through,
        ..
    } = layers;
    let mut in_the_way = false;
    for ((through, solid), &since) in stairs_through.iter_mut().zip(solid).zip(see_through) {
        in_the_way |= through.move_facing(since, solid, camera);
    }
    if let (true, Some(height)) = (in_the_way, cut) {
        marks.each(layers, |builder, from| builder.cut_down(from, height));
    }
}

#[cfg(test)]
mod tests;
