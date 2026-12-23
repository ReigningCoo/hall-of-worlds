//! What the server says of bags.

use bevy::prelude::*;
use shared::protocol::ServerMessage;

use super::assets::ensure_meshes;
use super::{BagAssets, Bags, set_bag};
use crate::common::{DrawnGround, Vanishing};
use crate::connection::FromServer;

/// What the server says of bags. Anything out of sight isn't mentioned, so it stays as
/// remembered. A new map forgets them all: the server says again what is remembered.
pub(super) fn read_server(
    mut from_server: MessageReader<FromServer>,
    mut assets: ResMut<BagAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut bags: ResMut<Bags>,
    mut commands: Commands,
    heights: Res<DrawnGround>,
    time: Res<Time>,
) {
    for FromServer(message) in from_server.read() {
        match message {
            ServerMessage::GroundSeen { at, load } => {
                ensure_meshes(&mut assets, &mut meshes, *load);
                let place = (*at, heights.origin);
                set_bag(&mut bags, &mut commands, &assets, place, *load);
            }
            // Gone: it shrinks away (`vanish.rs`).
            ServerMessage::GroundGone { at } => {
                if let Some(old) = bags.0.remove(at) {
                    let now = time.elapsed_secs();
                    commands
                        .entity(old.root)
                        .try_insert(Vanishing::shrinking(now));
                }
            }
            // (A welcome may be from another server, after logging out.)
            ServerMessage::Welcome { .. }
            | ServerMessage::EnterLevel(_)
            | ServerMessage::EnterHall { .. }
            | ServerMessage::OnWorldMap { .. }
            | ServerMessage::Teleported { .. } => {
                for (_, old) in std::mem::take(&mut bags.0) {
                    commands.entity(old.root).despawn();
                }
            }
            _ => {}
        }
    }
}
