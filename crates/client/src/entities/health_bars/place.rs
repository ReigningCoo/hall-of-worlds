//! Where a bar goes under a token.

use bevy::prelude::*;

use crate::view3d::TOKEN_DIAMETER;

/// How wide a bar is, in 3D units: a Medium creature's circle, whoever it is
/// under, so a tiny one's can be read and a giant's isn't a banner.
const WIDTH: f32 = TOKEN_DIAMETER;
/// How tall a bar is, as a share of its width.
const HEIGHT_OF_WIDTH: f32 = 0.12;
/// The gap over a bar, as a share of its width.
const GAP_OF_WIDTH: f32 = 0.03;
/// The solid border round a bar, in pixels, so it stands out from the ground
/// (owner, 2026-12-23): outside its coloured part, which stays the same size.
const BORDER: f32 = 2.0;
/// Its colour.
pub(in crate::entities) const BORDER_COLOUR: Color = Color::BLACK;

/// A bar's place just in front of a token's ring of `radius` (3D units),
/// clear of its feet and the target ring: `row` 0 first, 1 under that.
/// `None` if the token is off screen.
pub(in crate::entities) fn under_token(
    camera: &Camera,
    eye: &GlobalTransform,
    (token, radius): (&GlobalTransform, f32),
    ui_scale: f32,
    row: u8,
) -> Option<Node> {
    let middle = token.translation();
    // The circle's nearest edge to the camera, along the ground.
    let nearer = eye.back().with_y(0.0).normalize_or_zero() * radius;
    let on_screen = |at: Vec3| camera.world_to_viewport(eye, at).ok();
    let at = on_screen(middle)?;
    let side = on_screen(middle + eye.right() * (WIDTH / 2.0))?;
    let front = on_screen(middle + nearer)?;
    let scale = ui_scale.max(0.01);
    let inside = 2.0 * (side - at).length() / scale;
    let top = front.y / scale + inside * GAP_OF_WIDTH;
    let width = inside + 2.0 * BORDER;
    let height = (inside * HEIGHT_OF_WIDTH).max(3.0) + 2.0 * BORDER;
    Some(Node {
        position_type: PositionType::Absolute,
        left: px(at.x / scale - width / 2.0),
        top: px(top + f32::from(row) * (height + 2.0)),
        width: px(width),
        height: px(height),
        border: UiRect::all(px(BORDER)),
        ..default()
    })
}
