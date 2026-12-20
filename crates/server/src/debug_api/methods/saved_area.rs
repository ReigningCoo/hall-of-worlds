//! `server.save_area` and `server.saved_areas`: saving where a player is as
//! a Saved Area (`sites::saved_area`) and listing the ones in the folder.

use bevy::prelude::*;
use serde::Deserialize;
use shared::protocol::SavedAreaNews;

use super::super::{BrpResult, Value, json, params, refused};
use crate::sites::saved_area::{capture, folder, list, saved_news, write};
use crate::{Connections, ServerWorlds};

#[derive(Deserialize)]
pub(super) struct SaveAreaParams {
    /// Which connected player, in `server.state`'s order.
    #[serde(default)]
    player: usize,
    /// The file's name, letters, digits, `-` and `_`.
    name: String,
    /// In the wilderness, the square's cells across (16 to 256; 64 when
    /// left out).
    #[serde(default)]
    size: u16,
    /// Save over a file of that name already there.
    #[serde(default)]
    overwrite: bool,
}

/// `server.save_area { "name": "tavern", "overwrite": true }`: saves the site
/// the player is in, or a square of wilderness `size` cells across round
/// them; answers the file and how many levels, mobs and things.
pub(super) fn save_area(
    In(request): In<Option<Value>>,
    connections: Res<Connections>,
    mut worlds: ResMut<ServerWorlds>,
) -> BrpResult {
    let SaveAreaParams {
        player,
        name,
        size,
        overwrite,
    } = params(request)?;
    let client = (connections.clients().get(player))
        .ok_or_else(|| refused(format!("no player {player}")))?;
    let world = worlds.of(client.world);
    let area = capture(client, world, &name, size).map_err(refused)?;
    let path = write(&world.saved_areas.folder(), &area, overwrite).map_err(refused)?;
    let SavedAreaNews::Saved {
        levels,
        mobs,
        things,
        ..
    } = saved_news(&area)
    else {
        unreachable!("saved_news says what was saved")
    };
    Ok(json!({
        "path": path.display().to_string(),
        "levels": levels,
        "mobs": mobs,
        "things": things,
    }))
}

/// `server.saved_areas`: every Saved Area in the folder, with what is wrong
/// with those that won't load.
pub(super) fn saved_areas(In(_): In<Option<Value>>) -> BrpResult {
    let folder = folder();
    let areas: Vec<_> = (list(&folder).into_iter())
        .map(|(name, faults)| json!({ "name": name, "faults": faults }))
        .collect();
    Ok(json!({ "folder": folder.display().to_string(), "areas": areas }))
}
