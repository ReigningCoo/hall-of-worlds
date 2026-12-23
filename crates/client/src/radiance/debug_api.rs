//! `client.radiance`: tunes radiance cascades past Graphics › Lighting's
//! level, tries 8-bit light, and shows a pass's picture over the window. See
//! `docs/context/debug-api.md`.

use bevy::diagnostic::DiagnosticsStore;
use bevy::prelude::*;
use serde::Deserialize;
use server::debug_api::{AddDebugMethod, BrpResult, Value, json, params, refused};

use super::direct::DirectLights;
use super::gpu_times::{self, gpu_times};
use super::quality::FloatTargets;
use super::setting::drawing;
use super::stats::FrameTime;
use super::tuning::{Show, Tuning, base_probes};
use crate::common::{Preferences, RadianceLight};
use crate::dungeon_map::radiance_floors::ProbeGrid;

pub(super) fn add(app: &mut App) {
    gpu_times::add(app);
    app.add_debug_method("client.radiance", radiance);
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Params {
    /// `false` draws light into 8-bit pictures as where float ones can't
    /// be (Low's, whatever the level), `true` into float ones if it can.
    floats: Option<bool>,
    /// `true` rays skip by the distance field, `false` march evenly.
    field: Option<bool>,
    /// `true` the bilinear fix when merging cascades, `false` without.
    bilinear: Option<bool>,
    /// Moving lights' and fixed lights' discs' radius, in cells.
    disc_moving: Option<f32>,
    disc_fixed: Option<f32>,
    /// `true` moving lights lit directly in cascade 0, `false` as discs.
    direct: Option<bool>,
    /// `true` creatures throw shadows from those lights, `false` none.
    passers: Option<bool>,
    /// `"off"`, `"scene"`, `"albedo"`, `"distance"`, `"cascade<n>"`, `"light"`.
    show: Option<String>,
    per_cell: Option<f32>,
    most: Option<u32>,
    branching: Option<u32>,
    cascades: Option<usize>,
    interval: Option<f32>,
    strength: Option<f32>,
    gain: Option<f32>,
    bounce: Option<f32>,
    steps: Option<u32>,
    /// Light through a cell of the thickest fog is `e^-fog` (0 leaves fog
    /// out of the light), and the share of the light in it scattered back.
    fog: Option<f32>,
    scatter: Option<f32>,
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

/// `client.radiance {floats?, field?, bilinear?, disc_moving?, disc_fixed?, direct?, passers?, show?, per_cell?, most?, branching?, cascades?,
/// interval?, strength?, gain?, bounce?, steps?, fog?, scatter?}`: answers the level, the
/// tuning after the change (until the level or `floats` changes it again),
/// whether it draws, the area it covers, the smoothed frame time and the
/// last frame's GPU time by pass, and the probe grid.
#[allow(clippy::too_many_arguments)]
fn radiance(
    In(request): In<Option<Value>>,
    mut tuning: ResMut<Tuning>,
    (preferences, mut floats): (Res<Preferences>, Option<ResMut<FloatTargets>>),
    light: Res<RadianceLight>,
    grid: Res<ProbeGrid>,
    frame: Res<FrameTime>,
    store: Res<DiagnosticsStore>,
    direct: Res<DirectLights>,
) -> BrpResult {
    let asked: Params = params(request)?;
    let mut new = *tuning;
    if let Some(wanted) = asked.floats
        && let Some(floats) = floats.as_mut()
    {
        // `quality` follows it next frame, retuning everything.
        floats.set_if_neq(FloatTargets(wanted));
    }
    new.field = asked.field.unwrap_or(new.field);
    new.bilinear = asked.bilinear.unwrap_or(new.bilinear);
    new.direct = asked.direct.unwrap_or(new.direct);
    new.passers = asked.passers.unwrap_or(new.passers);
    for (wanted, disc) in [
        (asked.disc_moving, &mut new.disc_moving),
        (asked.disc_fixed, &mut new.disc_fixed),
    ] {
        if let Some(wanted) = wanted {
            if !(0.05..=2.0).contains(&wanted) {
                return Err(refused("a disc is 0.05 to 2 cells".to_string()));
            }
            *disc = wanted;
        }
    }
    if let Some(show) = asked.show {
        new.show = show_named(&show).ok_or_else(|| refused("no such picture".to_string()))?;
    }
    if let Some(per_cell) = asked.per_cell {
        if !(0.25..=16.0).contains(&per_cell) {
            return Err(refused("per_cell is 0.25 to 16".to_string()));
        }
        new.per_cell = per_cell;
    }
    if let Some(most) = asked.most {
        let top = super::SCENE_PIXELS / super::SCENE_PER_PROBE;
        if !(32..=top).contains(&most) {
            return Err(refused(format!("most is 32 to {top}")));
        }
        new.most = most;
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
    new.fog = asked.fog.map_or(new.fog, |fog| fog.clamp(0.0, 32.0));
    new.scatter = asked
        .scatter
        .map_or(new.scatter, |scatter| scatter.clamp(0.0, 0.95));
    tuning.set_if_neq(new);
    let atlases: Vec<_> = (0..new.cascades)
        .map(|i| new.atlas_of(base_probes(&grid), i).to_array())
        .collect();
    Ok(json!({
        "drawing": drawing(&light),
        "level": preferences.graphics.lighting.name(),
        "floats": floats.map(|floats| floats.0),
        "packed": new.packed,
        "field": new.field,
        "bilinear": new.bilinear,
        "disc_moving": new.disc_moving,
        "disc_fixed": new.disc_fixed,
        "direct": new.direct,
        "passers": new.passers,
        "direct_lights": direct.0.iter().map(|it| json!({"at": it.place.to_array(), "colour": it.colour.to_array(), "reach": it.reach})).collect::<Vec<_>>(),
        "show": format!("{:?}", new.show),
        "per_cell": new.per_cell,
        "most": new.most,
        "probes": base_probes(&grid).to_array(),
        "branching": new.branching,
        "cascades": new.cascades,
        "atlases": atlases,
        "interval": new.interval,
        "strength": new.strength,
        "gain": new.gain,
        "bounce": new.bounce,
        "steps": new.steps,
        "fog": new.fog,
        "scatter": new.scatter,
        "frame_ms": frame.0,
        "gpu_ms": gpu_times(&store),
        "area": grid.0.map(|g| [g.min.to_array(), g.max.to_array()]),
        "spacing": grid.0.map(|g| g.spacing()),
    }))
}
