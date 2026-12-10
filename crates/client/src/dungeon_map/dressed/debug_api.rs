//! `client.dress`: draws the level with a chosen wall and floor texture, to
//! look at one in the game. See `docs/context/debug-api.md`.

use bevy::prelude::*;
use serde::Deserialize;
use server::debug_api::{AddDebugMethod, BrpResult, Value, json, params};

use super::Dressed;

pub(super) fn add(app: &mut App) {
    app.add_debug_method("client.dress", dress);
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Params {
    /// A texture's name for the walls (`""` for the level's own).
    wall: Option<String>,
    /// A texture's name for the floors (`""` for the level's own).
    floor: Option<String>,
}

/// `client.dress {wall?, floor?}`: textures by name (`assets/textures/`)
/// in place of the level's wall and floor, `""` back to its own; answers the
/// wall and floor drawn before this.
fn dress(In(request): In<Option<Value>>, mut dressed: ResMut<Dressed>) -> BrpResult {
    let asked: Params = params(request)?;
    let answer = json!({
        "wall": dressed.now.map(|dressing| dressing.wall.name),
        "floor": dressed.now.map(|dressing| dressing.floor.name),
    });
    let keep = |name: String| (!name.is_empty()).then_some(name);
    if let Some(wall) = asked.wall {
        dressed.wall = keep(wall);
    }
    if let Some(floor) = asked.floor {
        dressed.floor = keep(floor);
    }
    Ok(answer)
}
