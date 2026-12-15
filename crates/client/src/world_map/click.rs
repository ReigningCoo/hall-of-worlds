//! Clicks on the terrain.

use bevy::prelude::*;
use shared::protocol::ClientMessage;

use super::point_under::PointUnder;
use crate::common::{ClickMode, PointerPosition};
use crate::connection::ToServer;
use crate::player::TravelTo;
use crate::view3d::ClickedToken;

/// A left click on the terrain sends the player travelling there (unless it
/// was on a clickable token, such as a poi: `site` handles those); in Teleport
/// Mode it asks the server to teleport them (dev tools).
pub(super) fn pick_on_click(
    mouse: Res<ButtonInput<MouseButton>>,
    mode: Res<ClickMode>,
    clicked: Res<ClickedToken>,
    pointer: Res<PointerPosition>,
    mut under: PointUnder,
    mut travel: MessageWriter<TravelTo>,
    mut to_server: MessageWriter<ToServer>,
) {
    if !mouse.just_pressed(MouseButton::Left) || clicked.0.is_some() {
        return;
    }
    let Some((x, y)) = pointer.0.and_then(|cursor| under.point(cursor)) else {
        return;
    };
    // Dev tools: Teleport Mode jumps there instead (through walls), if the
    // server allows it.
    if *mode == ClickMode::Teleport {
        to_server.write(ToServer(ClientMessage::DevTeleport { x, y }));
    } else {
        travel.write(TravelTo { x, y });
    }
}
