//! Saving where the player is as a Saved Area, and going into one, asked of
//! the server as the game does (`HOW_DEBUG_SAVED_AREA`).

use bevy::prelude::*;
use serde::Deserialize;
use server::debug_api::{BrpResult, Value, json, params, refused};
use shared::protocol::{ClientMessage, SavedAreaAsk};

use crate::connection::ToServer;
use crate::dev_tools::saved_area::enter;

#[derive(Deserialize)]
pub(super) struct SaveAreaParams {
    name: String,
    /// In the wilderness, the square's cells across (0: the usual 64).
    #[serde(default)]
    size: u16,
    #[serde(default)]
    overwrite: bool,
}

/// `client.save_area { "name": "tavern", "overwrite": true }`: asks the
/// server to save the site the player is in, or a square of wilderness
/// `size` cells across round them; it answers with a notice.
pub(super) fn save_area(
    In(request): In<Option<Value>>,
    mut to_server: MessageWriter<ToServer>,
) -> BrpResult {
    let SaveAreaParams {
        name,
        size,
        overwrite,
    } = params(request)?;
    let ask = SavedAreaAsk::Save {
        name: name.clone(),
        size,
        overwrite,
    };
    to_server.write(ToServer(ClientMessage::DevSavedArea(ask)));
    Ok(json!({ "name": name }))
}

#[derive(Deserialize)]
pub(super) struct SavedAreaParams {
    name: String,
    mobs: Option<String>,
    count: Option<u8>,
}

/// `client.saved_area { "name": "tavern", "mobs": "Wolf", "count": 3 }`:
/// goes into a Saved Area, read fresh from its file, with its own mobs
/// (none given, or "Default"), "None", or some of a kind. Its stairs lead
/// back.
pub(super) fn saved_area(
    In(request): In<Option<Value>>,
    mut to_server: MessageWriter<ToServer>,
) -> BrpResult {
    let SavedAreaParams { name, mobs, count } = params(request)?;
    let ask = enter(name.clone(), mobs.as_deref(), count).map_err(|why| refused(&why))?;
    to_server.write(ToServer(ClientMessage::DevSavedArea(ask)));
    Ok(json!({ "name": name }))
}
