//! The mark on a button that opens a submenu: a thin half circle just
//! outside it, on the side away from the menu's centre, the way its submenu
//! opens (owner, 2026-12-15).

use std::f32::consts::FRAC_PI_4;

use bevy::prelude::*;

use super::super::geometry::BUTTON;

/// How far outside the button the half circle runs.
const GAP: f32 = 5.0;
/// How thick it is.
const LINE: f32 = 3.0;

/// Spawns the half circle round a button whose middle is `offset` from the
/// centre, facing `angle` (radians clockwise from 12), in `colour`.
///
/// Bevy's interface has no arcs, so it is two round nodes edged only along
/// their top, each a quarter, turned either side of `angle`.
pub(super) fn spawn_opens(hub: &mut ChildSpawnerCommands, offset: Vec2, angle: f32, colour: Color) {
    let size = BUTTON + 2.0 * GAP;
    for turn in [angle - FRAC_PI_4, angle + FRAC_PI_4] {
        let node = Node {
            position_type: PositionType::Absolute,
            left: px(offset.x - size / 2.0),
            top: px(offset.y - size / 2.0),
            width: px(size),
            height: px(size),
            border: UiRect::all(px(LINE)),
            border_radius: BorderRadius::MAX,
            ..default()
        };
        let edge = BorderColor {
            top: colour,
            ..BorderColor::all(Color::NONE)
        };
        hub.spawn((node, edge, UiTransform::from_rotation(Rot2::radians(turn))));
    }
}
