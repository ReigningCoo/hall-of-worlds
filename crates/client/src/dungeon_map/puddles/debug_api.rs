//! `client.wetness {find?}`: the weather at the site's place now (rain,
//! temperature) and how wet and snowy its ground is drawn; `find: <hours>`
//! also looks that far ahead for the first time the rain is heavy (over 0.5),
//! answering the game hour to `client.set_time` to; `at: [x, y]` asks about
//! that world map place instead. See
//! `docs/context/debug-api.md`.

use bevy::prelude::*;
use serde::Deserialize;
use server::debug_api::{AddDebugMethod, BrpResult, Value, json, params, refused};

use super::wetness::wetness;
use crate::common::{CurrentWorld, ServerClock, WorldReturn};

pub(super) fn add(app: &mut App) {
    app.add_debug_method("client.wetness", wetness_now);
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct WetnessParams {
    find: Option<f64>,
    at: Option<(i64, i64)>,
}

fn wetness_now(
    In(request): In<Option<Value>>,
    clock: Res<ServerClock>,
    world: Option<Res<CurrentWorld>>,
    place: Res<WorldReturn>,
) -> BrpResult {
    let asked: WetnessParams = params(request)?;
    let world = world.ok_or_else(|| refused("No world"))?;
    let (x, y) = asked.at.unwrap_or((place.0.x, place.0.y));
    let hours = clock.hours();
    let rain_at = |at: f64| world.weather.sample(x, y, at).rain;
    let temperature = world
        .climate
        .sample(x, y, world.params.sea_level)
        .temperature;
    let ground = wetness(rain_at, hours, temperature);
    let heavy = asked.find.and_then(|ahead| {
        let steps = (ahead * 6.0).ceil() as u32;
        (0..=steps)
            .map(|step| hours + f64::from(step) / 6.0)
            .find(|&at| rain_at(at) > 0.5)
    });
    Ok(json!({
        "hours": hours,
        "rain": rain_at(hours),
        "temperature": temperature,
        "wet": ground.wet,
        "snow": ground.snow,
        "heavy_rain_at": heavy,
    }))
}
