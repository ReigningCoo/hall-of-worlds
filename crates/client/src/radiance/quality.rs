//! Graphics › Lighting's levels (radiance cascades plan PR 7): the sizes and
//! passes each sets, and Low's 8-bit pictures where float ones can't be
//! drawn to (WebGL 2 without `EXT_color_buffer_float`).

use bevy::prelude::*;
use bevy::render::render_resource::{TextureFormat, TextureUsages};
use bevy::render::renderer::RenderAdapter;

use super::tuning::{Show, Tuning};
use crate::common::{Lighting, Preferences};

/// Whether float pictures can be drawn to here, found once the graphics card
/// is known; `client.radiance` can say no to try Low's 8-bit pictures.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct FloatTargets(pub(super) bool);

/// Asks the graphics card whether it can draw to `Rgba16Float`.
pub(super) fn find_float_targets(mut commands: Commands, adapter: Option<Res<RenderAdapter>>) {
    let Some(adapter) = adapter else {
        return;
    };
    let features = adapter.get_texture_format_features(TextureFormat::Rgba16Float);
    let drawable = features
        .allowed_usages
        .contains(TextureUsages::RENDER_ATTACHMENT);
    if !drawable {
        info!("Float pictures can't be drawn to: lighting stays at Low in 8 bits");
    }
    commands.insert_resource(FloatTargets(drawable));
}

/// Light through a cell of the thickest fog (steam) is `e^-2.5` (8%):
/// Fog Here's (80) dims it to about a tenth over three cells, as sight is
/// cut short, and mist (about 40) over six (`shared::fog`).
const FOG: f32 = 2.5;

/// The share of the light in fog scattered back: haloes round lights. Not on
/// Low, which only dims light through fog, as it has no bounces either.
const SCATTER: f32 = 0.7;

impl Tuning {
    /// A level's tuning; without float pictures every level is Low, packed.
    pub(super) fn of_level(level: Lighting, floats: bool) -> Self {
        let level = if floats { level } else { Lighting::Low };
        // Cascade 0's probes a cell, the most each way (the scene twice
        // that), rays ×2 or ×4 a cascade, cascades, steps, the distance field
        // and bounces; light scattered by fog and creatures' shadows but on Low.
        let (per_cell, most, branching, cascades, steps, field, bounce) = match level {
            Lighting::Low => (2.0, 128, 2, 6, 48, false, 0.0),
            Lighting::Medium => (4.0, 128, 4, 5, 32, true, 0.5),
            Lighting::High => (4.0, 256, 4, 5, 32, true, 0.5),
        };
        let scatter = if level == Lighting::Low { 0.0 } else { SCATTER };
        Self {
            per_cell,
            most,
            branching,
            cascades,
            interval: 1.5,
            strength: 0.25,
            gain: 1.0,
            bounce,
            steps,
            field,
            packed: !floats,
            bilinear: false,
            disc_moving: 0.6,
            disc_fixed: 0.2,
            direct: true,
            passers: level != Lighting::Low,
            fog: FOG,
            scatter,
            show: Show::Off,
        }
    }
}

/// Sets the tuning by the level chosen, when it or what can be drawn to
/// changes; what `client.radiance` shows, the bilinear fix, the discs'
/// sizes and direct light are kept.
pub(super) fn follow_quality(
    preferences: Res<Preferences>,
    floats: Res<FloatTargets>,
    mut tuning: ResMut<Tuning>,
    mut followed: Local<Option<(Lighting, FloatTargets)>>,
) {
    let wanted = (preferences.graphics.lighting, *floats);
    if *followed == Some(wanted) {
        return;
    }
    *followed = Some(wanted);
    let kept = *tuning;
    tuning.set_if_neq(Tuning {
        show: kept.show,
        bilinear: kept.bilinear,
        disc_moving: kept.disc_moving,
        disc_fixed: kept.disc_fixed,
        direct: kept.direct,
        ..Tuning::of_level(wanted.0, wanted.1.0)
    });
}

#[cfg(test)]
mod tests;
