//! `client.lava_crust {rain?, celsius?, clear?}`: puts weather in place of
//! the real one for lava's crust (`crust.rs`), rain from 0 to 1 and °C (one
//! missing keeps what it was), or `clear: true` goes back to the real
//! weather; answers whether the level's lava is under the sky, whether the
//! weather counts now (Floor Textures on), the weather
//! used, the share wanted and the share drawn now. See
//! `docs/context/debug-api.md`.

use bevy::prelude::*;
use serde::Deserialize;
use server::debug_api::{AddDebugMethod, BrpResult, Value, json, params};

use super::crust::{ForcedCrustWeather, KeptCrust, lava_under_sky};
use crate::common::CurrentDungeon;

pub(super) fn add(app: &mut App) {
    app.add_debug_method("client.lava_crust", lava_crust);
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct CrustParams {
    rain: Option<f32>,
    celsius: Option<f32>,
    clear: bool,
}

fn lava_crust(
    In(request): In<Option<Value>>,
    mut commands: Commands,
    dungeon: Res<CurrentDungeon>,
    kept: Res<KeptCrust>,
    forced: Option<Res<ForcedCrustWeather>>,
) -> BrpResult {
    let asked: CrustParams = params(request)?;
    let mut forcing = forced.as_deref().copied();
    if asked.clear {
        commands.remove_resource::<ForcedCrustWeather>();
        forcing = None;
    } else if asked.rain.is_some() || asked.celsius.is_some() {
        let (rain, celsius) = forcing.map_or(kept.weather, |f| (f.rain, f.celsius));
        let weather = ForcedCrustWeather {
            rain: asked.rain.unwrap_or(rain),
            celsius: asked.celsius.unwrap_or(celsius),
        };
        commands.insert_resource(weather);
        forcing = Some(weather);
    }
    Ok(json!({
        "under_sky": lava_under_sky(&dungeon),
        "weathered": kept.weathered,
        "rain": kept.weather.0,
        "celsius": kept.weather.1,
        "forced": forcing.map(|f| json!({ "rain": f.rain, "celsius": f.celsius })),
        "wanted": kept.wanted,
        "drawn": kept.drawn,
    }))
}
