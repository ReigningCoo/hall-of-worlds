//! Where a bar goes under a token.

use bevy::prelude::*;

use super::edge::PLAIN;
use crate::view3d::TOKEN_DIAMETER;

/// How wide a bar is, in 3D units: a Medium creature's circle, whoever it is
/// under, so a tiny one's can be read and a giant's isn't a banner.
const WIDTH: f32 = TOKEN_DIAMETER;
/// How tall a bar is, as a share of its width.
const HEIGHT_OF_WIDTH: f32 = 0.12;
/// The gap over a bar, as a share of its width.
const GAP_OF_WIDTH: f32 = 0.03;
/// The gap between a bar and the one under it, in pixels.
const BETWEEN: f32 = 2.0;
/// The colour of a bar's border (`edge::PLAIN`).
pub(in crate::entities) const BORDER_COLOUR: Color = Color::BLACK;

/// Which of a token's bars it is.
#[derive(Clone, Copy, Debug)]
pub(in crate::entities) enum Row {
    /// Its health bar, with a border this wide.
    Health { edge: f32 },
    /// One under its health bar, whose border is this wide.
    Under { edge: f32 },
}

/// A bar's place just in front of a token's ring of `radius` (3D units),
/// clear of its feet and the target ring, or under another bar there.
/// `None` if the token is off screen.
pub(in crate::entities) fn under_token(
    camera: &Camera,
    eye: &GlobalTransform,
    (token, radius): (&GlobalTransform, f32),
    ui_scale: f32,
    row: Row,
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
    let tall = |edge: f32| (inside * HEIGHT_OF_WIDTH).max(3.0) + 2.0 * edge;
    let (edge, down) = match row {
        Row::Health { edge } => (edge, 0.0),
        Row::Under { edge } => (PLAIN, tall(edge) + BETWEEN),
    };
    let width = inside + 2.0 * edge;
    Some(Node {
        position_type: PositionType::Absolute,
        left: px(at.x / scale - width / 2.0),
        top: px(top + down),
        width: px(width),
        height: px(tall(edge)),
        border: UiRect::all(px(edge)),
        ..default()
    })
}
