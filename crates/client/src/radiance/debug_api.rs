//! `client.radiance`: switches radiance cascades on or off whatever the
//! setting, tunes them, and shows a pass's picture over the window. See
//! `docs/context/debug-api.md`.

use bevy::diagnostic::DiagnosticsStore;
use bevy::prelude::*;
use serde::Deserialize;
use server::debug_api::{AddDebugMethod, BrpResult, Value, json, params, refused};

use super::gpu_times::{self, gpu_times};
use super::setting::drawing;
use super::stats::FrameTime;
use super::tuning::{Show, Tuning};
use crate::common::RadianceLight;
use crate::dungeon_map::radiance_floors::MaskArea;

pub(super) fn add(app: &mut App) {
    gpu_times::add(app);
    app.add_debug_method("client.radiance", radiance);
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Params {
    /// `"on"` or `"off"` whatever Graphics › Lighting says, or `"setting"`.
    force: Option<String>,
    /// `"off"`, `"scene"`, `"albedo"`, `"distance"`, `"cascade<n>"`, `"light"`.
    show: Option<String>,
    probes: Option<u32>,
    branching: Option<u32>,
    cascades: Option<usize>,
    interval: Option<f32>,
    strength: Option<f32>,
    gain: Option<f32>,
    bounce: Option<f32>,
    steps: Option<u32>,
}

fn show_named(name: &str) -> Option<Show> {
    Some(match name {
        "off" => Show::Off,
        "scene" => Show::Scene,
        "albedo" => Show::Albedo,
        "distance" => Show::Distance,
        "light" => Show::Light,
        _ => Show::Cascade(name.strip_prefix("cascade")?.parse().ok()?),
    })
}

/// `client.radiance {force?, show?, probes?, branching?, cascades?, interval?,
/// strength?, gain?, bounce?, steps?}`: answers the tuning after the change,
/// whether it draws, the area it covers, the smoothed frame time and the
/// last frame's GPU time by pass.
fn radiance(
    In(request): In<Option<Value>>,
    mut tuning: ResMut<Tuning>,
    light: Res<RadianceLight>,
    area: Res<MaskArea>,
    frame: Res<FrameTime>,
    store: Res<DiagnosticsStore>,
) -> BrpResult {
    let asked: Params = params(request)?;
    let mut new = *tuning;
    if let Some(force) = asked.force {
        new.forced = match force.as_str() {
            "on" => Some(true),
            "off" => Some(false),
            "setting" => None,
            _ => return Err(refused("force is on, off or setting".to_string())),
        };
    }
    if let Some(show) = asked.show {
        new.show = show_named(&show).ok_or_else(|| refused("no such picture".to_string()))?;
    }
    if let Some(probes) = asked.probes {
        if !probes.is_power_of_two() || !(16..=1024).contains(&probes) {
            return Err(refused(
                "probes is a power of two from 16 to 1024".to_string(),
            ));
        }
        new.probes = probes;
    }
    if let Some(branching) = asked.branching {
        if branching != 2 && branching != 4 {
            return Err(refused("branching is 2 or 4".to_string()));
        }
        new.branching = branching;
    }
    if let Some(cascades) = asked.cascades {
        if !(1..=super::MAX_CASCADES).contains(&cascades) {
            return Err(refused("cascades is 1 to 8".to_string()));
        }
        new.cascades = cascades;
    }
    new.interval = asked.interval.unwrap_or(new.interval);
    new.strength = asked.strength.unwrap_or(new.strength);
    new.gain = asked.gain.unwrap_or(new.gain);
    new.bounce = asked.bounce.unwrap_or(new.bounce);
    new.steps = asked.steps.map_or(new.steps, |steps| steps.clamp(1, 64));
    tuning.set_if_neq(new);
    let atlases: Vec<_> = (0..new.cascades)
        .map(|i| new.atlas_of(i).to_array())
        .collect();
    Ok(json!({
        "drawing": drawing(&light),
        "forced": new.forced,
        "show": format!("{:?}", new.show),
        "probes": new.probes,
        "branching": new.branching,
        "cascades": new.cascades,
        "atlases": atlases,
        "interval": new.interval,
        "strength": new.strength,
        "gain": new.gain,
        "bounce": new.bounce,
        "steps": new.steps,
        "frame_ms": frame.0,
        "gpu_ms": gpu_times(&store),
        "area": area.0.map(|(min, max)| [min.to_array(), max.to_array()]),
    }))
}
