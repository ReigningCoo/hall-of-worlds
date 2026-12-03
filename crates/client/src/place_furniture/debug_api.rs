//! `client.place {toggle?, at?, turn?, click?}`: Place as the panel and the
//! map would work it, so it can be tested without a pointer: turns placing
//! on or off, puts the ghost on a cell as the pointer would, turns it, and
//! clicks there. Answers whether placing is on, the item chosen, the ghost's
//! piece and whether it fits (or why not). See `docs/context/debug-api.md`.

use bevy::prelude::*;
use serde::Deserialize;
use server::debug_api::{AddDebugMethod, BrpResult, Value, json, params};

use super::panel::clockwise;
use super::{Placing, TogglePlacing};
use crate::common::{ClickMode, FurnitureClicked, PlacingGhost};

pub(super) fn add(app: &mut App) {
    app.add_debug_method("client.place", place);
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct PlaceParams {
    toggle: bool,
    /// The cell under the pointer.
    at: Option<(i64, i64)>,
    turn: bool,
    /// A click on `at` (or the ghost's cell).
    click: bool,
}

fn place(
    In(request): In<Option<Value>>,
    mut placing: ResMut<Placing>,
    mode: Res<ClickMode>,
    mut ghost: ResMut<PlacingGhost>,
    mut toggled: MessageWriter<TogglePlacing>,
    mut clicked: MessageWriter<FurnitureClicked>,
) -> BrpResult {
    let asked: PlaceParams = params(request)?;
    if asked.toggle {
        toggled.write(TogglePlacing);
    }
    if let Some(at) = asked.at {
        ghost.under = Some(at);
    }
    if asked.turn {
        placing.facing = clockwise(placing.facing);
    }
    if asked.click
        && let Some((x, y)) = asked.at.or(ghost.under)
    {
        clicked.write(FurnitureClicked { x, y });
    }
    Ok(json!({
        "placing": *mode == ClickMode::PlaceOwn,
        "item": placing.item,
        "facing": format!("{:?}", placing.facing),
        "piece": ghost.piece.map(|piece| format!("{piece:?}")),
        "fits": ghost.fits.map(|fits| match fits {
            Ok(()) => "yes".to_owned(),
            Err(why) => why.words().to_owned(),
        }),
    }))
}
