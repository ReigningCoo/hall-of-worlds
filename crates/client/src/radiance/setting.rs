//! Graphics › Lighting: on Radiance (or `client.radiance` forcing it) every
//! pass draws while a site is shown and the mask has an area, and the light
//! texture and cascade 0 are offered to the surfaces; on Cells the cameras
//! are off.

use bevy::prelude::*;

use super::pass::{CascadePass, RadianceCamera};
use super::targets::Targets;
use super::tuning::Tuning;
use crate::common::{Lighting, Preferences, RadianceLight, RadianceLit};
use crate::dungeon_map::radiance_floors::ProbeGrid;

/// Whether radiance should draw now.
fn wanted(preferences: &Preferences, tuning: &Tuning, grid: &ProbeGrid) -> bool {
    let chosen = preferences.graphics.lighting == Lighting::Radiance;
    tuning.forced.unwrap_or(chosen) && grid.0.is_some()
}

/// What the surfaces read: the light, cascade 0 and how the gather treats it.
fn offered(targets: &Targets, tuning: &Tuning, preferences: &Preferences) -> RadianceLit {
    RadianceLit {
        light: targets.light.clone(),
        rays: targets.cascades[0].clone(),
        tile: tuning.tile_of(0),
        gain: tuning.gain,
        least: preferences.graphics.least_light(),
    }
}

/// Switches the cameras and the surfaces' light by the setting.
pub(super) fn follow_setting(
    (preferences, tuning, grid): (Res<Preferences>, Res<Tuning>, Res<ProbeGrid>),
    targets: Res<Targets>,
    mut cameras: Query<(&mut Camera, Option<&CascadePass>), With<RadianceCamera>>,
    mut light: ResMut<RadianceLight>,
) {
    let on = wanted(&preferences, &tuning, &grid);
    for (mut camera, cascade) in &mut cameras {
        let used = cascade.is_none_or(|pass| pass.0 < tuning.cascades);
        if camera.is_active != (on && used) {
            camera.is_active = on && used;
        }
    }
    light.set_if_neq(RadianceLight(
        on.then(|| offered(&targets, &tuning, &preferences)),
    ));
}

/// Leaving the site: nothing draws, and surfaces go back to the cell light.
pub(super) fn switch_off(
    mut cameras: Query<&mut Camera, With<RadianceCamera>>,
    mut light: ResMut<RadianceLight>,
) {
    for mut camera in &mut cameras {
        camera.is_active = false;
    }
    light.set_if_neq(RadianceLight(None));
}

/// Whether radiance is drawing, for the stats and the debug API.
pub(super) fn drawing(light: &RadianceLight) -> bool {
    light.0.is_some()
}
