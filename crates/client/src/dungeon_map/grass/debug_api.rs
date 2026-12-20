//! `client.grass {force?}`: how many chunks and blades of grass are drawn,
//! and the setting in use; `force: "off" | "low" | "high"` draws that over
//! Graphics › Grass, `force: null` gives it back. See
//! `docs/context/debug-api.md`.

use bevy::prelude::*;
use server::debug_api::{AddDebugMethod, BrpResult, Value, json, refused};

use super::{GrassForce, GrassStats};
use crate::common::{Grass, Preferences};

pub(super) fn add(app: &mut App) {
    app.add_debug_method("client.grass", grass_now);
}

fn grass_now(
    In(request): In<Option<Value>>,
    mut force: ResMut<GrassForce>,
    stats: Res<GrassStats>,
    preferences: Res<Preferences>,
) -> BrpResult {
    // Missing: left as it is; null: given back to the setting.
    if let Some(wanted) = request.as_ref().and_then(|asked| asked.get("force")) {
        force.0 = match wanted {
            Value::Null => None,
            Value::String(name) => Some(
                (Grass::ALL.into_iter())
                    .find(|grass| grass.name().eq_ignore_ascii_case(name))
                    .ok_or_else(|| refused("force is off, low, high or null"))?,
            ),
            _ => return Err(refused("force is off, low, high or null")),
        };
    }
    let setting = force.0.unwrap_or(preferences.graphics.grass);
    Ok(json!({
        "setting": setting.name(),
        "forced": force.0.is_some(),
        "chunks": stats.chunks,
        "blades": stats.blades,
    }))
}
