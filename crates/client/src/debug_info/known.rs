//! What the report needs that no other module keeps: the
//! poi the player stands in the cutout of in the wilderness, and the site a
//! debug tool made, if they are in one.

use bevy::prelude::*;
use shared::debug_report::DevPlace;
use shared::poi::PoiKind;
use shared::protocol::{ClientMessage, ServerMessage};

use crate::common::ServerStatus;
use crate::connection::{FromServer, ToServer};

#[derive(Resource, Default)]
pub(super) struct Known {
    /// In the wilderness, the poi whose cutout the player stands in.
    pub in_poi: Option<PoiKind>,
    /// A site asked of Generate POI, Dev Area or Load, until the player enters it.
    asked: Option<DevPlace>,
    /// The site the player is in, if a debug tool made it.
    pub dev: Option<DevPlace>,
}

/// Notes a site asked for by a debug tool.
pub(super) fn note_sent(mut sent: MessageReader<ToServer>, mut known: ResMut<Known>) {
    for ToServer(message) in sent.read() {
        match message {
            &ClientMessage::DevGenerateSite { kind, seed, ruin } => {
                known.asked = Some(DevPlace::Site { kind, seed, ruin });
            }
            ClientMessage::DevGenerateArea(area) => {
                known.asked = Some(DevPlace::Area(area.checked()));
            }
            // Load: the debug tool's site it makes again.
            ClientMessage::DevGoToPlace(ask) if ask.dev.is_some() => known.asked = ask.dev,
            _ => {}
        }
    }
}

/// Keeps up with what the server tells. A site asked for is forgotten once the
/// server has answered, or the connection is lost; not on `Welcome`, as Load
/// into another world is welcomed there before it enters the site.
pub(super) fn note_told(
    mut told: MessageReader<FromServer>,
    status: Res<ServerStatus>,
    mut known: ResMut<Known>,
) {
    if known.asked.is_some() && !status.is_connected() {
        known.asked = None;
    }
    for FromServer(message) in told.read() {
        match message {
            ServerMessage::Welcome { .. } => {
                known.dev = None;
            }
            // Coming into a site: the one asked for, if one was, else no
            // debug tool's.
            ServerMessage::EnterLevel(info) if info.entering_site => {
                known.dev = info.kind.poi().and(known.asked.take());
                known.in_poi = None;
            }
            // Load's answer: there already, or refused.
            ServerMessage::DevPlace(_) => known.asked = None,
            ServerMessage::InPoi { kind, .. } => known.in_poi = *kind,
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests;
