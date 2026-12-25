//! `client.astrolabe`: what the player's Astrolabe shows, and showing something
//! else on it for pictures, only in this client.

use bevy::prelude::*;
use serde::Deserialize;
use server::debug_api::{AddDebugMethod, BrpResult, Value, json, params, refused};
use shared::dark_gate::{FULL_RECOVERY, GateState};
use shared::hall::{CODE_LENGTH, GateCode, GatePlace};
use shared::protocol::ChosenGate;

use super::place::Standing;
use super::planet::Planet;
use crate::common::Astrolabe;

#[derive(Deserialize)]
struct Asked {
    /// Runes to show, by number: a gate's, or none's.
    runes: Option<Vec<u8>>,
    /// How the gate is: `"working"`, `"dark"` or `"recovering"`.
    state: Option<String>,
    /// How far a recovering one is, 0 to 100.
    percent: Option<u32>,
    /// Whether the player can go through a dark one.
    #[serde(default)]
    open: bool,
}

pub(super) fn add(app: &mut App) {
    app.add_debug_method("client.astrolabe", astrolabe);
}

fn astrolabe(
    In(request): In<Option<Value>>,
    mut shown: ResMut<Astrolabe>,
    standing: Res<Standing>,
    planet: Res<Planet>,
) -> BrpResult {
    let asked: Asked = params(request)?;
    if let Some(runes) = asked.runes {
        let runes = <[u8; CODE_LENGTH]>::try_from(runes)
            .map_err(|_| refused(format!("an address is {CODE_LENGTH} runes")))?;
        let code = GateCode(runes);
        shown.code = Some(code);
        shown.gate = code.place().map(working);
    }
    if let Some(state) = asked.state {
        let state = match state.as_str() {
            "working" => GateState::Working,
            "dark" => GateState::Dark,
            "recovering" => {
                let share = asked.percent.unwrap_or(50).min(100) as u64;
                let share = share * FULL_RECOVERY as u64 / 100;
                GateState::Recovering { share: share as _ }
            }
            _ => return Err(refused("state is working, dark or recovering")),
        };
        let gate = shown.gate.as_mut();
        let gate = gate.ok_or_else(|| refused("no gate is shown"))?;
        gate.state = state;
        gate.open = state != GateState::Dark || asked.open;
    }
    let built = standing.0.as_ref();
    Ok(json!({
        "runes": shown.code.map(|code| code.0),
        "gate": shown.gate,
        "standing": built.is_some(),
        "in_sight": built.is_some_and(|built| built.in_sight),
        "planet_filled": planet.is_filled(),
    }))
}

fn working(place: GatePlace) -> ChosenGate {
    ChosenGate {
        place: place.number(),
        state: GateState::Working,
        open: true,
    }
}
