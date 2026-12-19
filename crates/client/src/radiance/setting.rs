//! Radiance is the only light in sites: every pass draws while a site other
//! than the Hall of Worlds is shown and the mask has an area, and the light
//! texture and cascade 0 are offered to the surfaces. The distance field's
//! passes draw only when the tuning asks for it, and with 8-bit pictures
//! (`Tuning::packed`) no pass draws through an HDR view.

use bevy::camera::Hdr;
use bevy::prelude::*;
use shared::protocol::LevelKind;

use super::pass::{CascadePass, FieldPass, RadianceCamera};
use super::targets::Targets;
use super::tuning::Tuning;
use crate::common::{CurrentDungeon, Preferences, RadianceLight, RadianceLit};
use crate::dungeon_map::radiance_floors::ProbeGrid;

/// Whether radiance should draw now: never in the Hall, lit evenly.
fn wanted(dungeon: &CurrentDungeon, grid: &ProbeGrid) -> bool {
    let in_hall = matches!(
        dungeon.info.as_ref().map(|info| &info.kind),
        Some(LevelKind::Hall { .. })
    );
    grid.0.is_some() && !in_hall
}

/// What the surfaces read: the light, cascade 0 and how the gather treats it.
fn offered(targets: &Targets, tuning: &Tuning, preferences: &Preferences) -> RadianceLit {
    RadianceLit {
        light: targets.light.clone(),
        rays: targets.cascades[0].clone(),
        tile: tuning.tile_of(0),
        gain: tuning.gain,
        least: preferences.graphics.least_light(),
        packed: tuning.packed,
    }
}

/// Switches the cameras on while drawing, and offers the surfaces the light.
#[allow(clippy::type_complexity)]
pub(super) fn follow_setting(
    mut commands: Commands,
    (preferences, tuning, grid): (Res<Preferences>, Res<Tuning>, Res<ProbeGrid>),
    (targets, dungeon): (Res<Targets>, Res<CurrentDungeon>),
    mut cameras: Query<
        (
            Entity,
            &mut Camera,
            Option<&CascadePass>,
            Has<FieldPass>,
            Has<Hdr>,
        ),
        With<RadianceCamera>,
    >,
    mut light: ResMut<RadianceLight>,
) {
    let on = wanted(&dungeon, &grid);
    for (entity, mut camera, cascade, field, hdr) in &mut cameras {
        let used = cascade.is_none_or(|pass| pass.0 < tuning.cascades) && (!field || tuning.field);
        if camera.is_active != (on && used) {
            camera.is_active = on && used;
        }
        // Float pictures keep light over 1 only through an HDR view; 8-bit
        // ones can't be drawn through one.
        if hdr == tuning.packed {
            if tuning.packed {
                commands.entity(entity).remove::<Hdr>();
            } else {
                commands.entity(entity).insert(Hdr);
            }
        }
    }
    light.set_if_neq(RadianceLight(
        on.then(|| offered(&targets, &tuning, &preferences)),
    ));
}

/// Leaving the site: nothing draws.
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
