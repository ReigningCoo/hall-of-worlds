//! Graphics › Lighting: on Radiance (or `client.radiance` forcing it) every
//! pass draws while a site is shown and the mask has an area, and the light
//! texture is offered to the floors; on Cells the cameras are off.

use bevy::prelude::*;

use super::pass::{CascadePass, RadianceCamera};
use super::targets::Targets;
use super::tuning::Tuning;
use crate::common::{Lighting, Preferences, RadianceLight};
use crate::dungeon_map::radiance_floors::MaskArea;

/// Whether radiance should draw now.
fn wanted(preferences: &Preferences, tuning: &Tuning, area: &MaskArea) -> bool {
    let chosen = preferences.graphics.lighting == Lighting::Radiance;
    tuning.forced.unwrap_or(chosen) && area.0.is_some()
}

/// Switches the cameras and the floors' light by the setting.
pub(super) fn follow_setting(
    (preferences, tuning, area): (Res<Preferences>, Res<Tuning>, Res<MaskArea>),
    targets: Res<Targets>,
    mut cameras: Query<(&mut Camera, Option<&CascadePass>), With<RadianceCamera>>,
    mut light: ResMut<RadianceLight>,
) {
    let on = wanted(&preferences, &tuning, &area);
    for (mut camera, cascade) in &mut cameras {
        let used = cascade.is_none_or(|pass| pass.0 < tuning.cascades);
        if camera.is_active != (on && used) {
            camera.is_active = on && used;
        }
    }
    light.set_if_neq(RadianceLight(on.then(|| targets.light.clone())));
}

/// Leaving the site: nothing draws, and floors go back to the cell light.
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
