//! The crystal's material (`assets/shaders/crystal.wesl`): the shader traces
//! the planet and does all the moving by its own clock, so this is written only
//! when what is shown changes.

use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

use super::look::CrystalLook;
use super::place::Standing;
use super::planet::Planet;
use crate::common::Preferences;

/// Turns of the planet a second: a whole number in the hour Bevy's clock wraps
/// at, so it never jumps. One in 45 seconds.
const TURNS: f32 = 80.0 / 3600.0;
/// Where round the planet it starts, and stays under Reduce Motion.
const START: f32 = 0.3;

/// Order matches `struct Crystal` in `crystal_look.wesl`; whole `vec4`s.
#[derive(ShaderType, Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct CrystalParams {
    /// `x`: turns a second (0 still), `y`: 1 with a gate to show, `z`: where
    /// round it starts, `w`: 1 while something beyond the Hall answers.
    look: Vec4,
    /// `Ease::uniform`s.
    smear: Vec4,
    cracks: Vec4,
}

impl CrystalParams {
    /// Black with no gate, and until its planet's picture is begun (`there`).
    pub(super) fn new(look: &CrystalLook, there: bool, still: bool) -> Self {
        let there = look.place.is_some() && there;
        Self {
            look: Vec4::new(
                if still { 0.0 } else { TURNS },
                if there { 1.0 } else { 0.0 },
                START,
                if look.answers { 1.0 } else { 0.0 },
            ),
            smear: look.smear.uniform(),
            cracks: look.cracks.uniform(),
        }
    }
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone, Default, PartialEq)]
pub(super) struct CrystalMaterial {
    #[uniform(0)]
    params: CrystalParams,
    #[texture(1)]
    #[sampler(2)]
    planet: Option<Handle<Image>>,
}

impl Material for CrystalMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/crystal.wesl".into()
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

/// When the gate, how it looks, its planet's picture or Reduce Motion changes.
pub(super) fn follow(
    look: Res<CrystalLook>,
    planet: Res<Planet>,
    preferences: Res<Preferences>,
    standing: Res<Standing>,
    mut materials: ResMut<Assets<CrystalMaterial>>,
) {
    let changed = look.is_changed() || preferences.is_changed() || standing.is_changed();
    let Some(built) = &standing.0 else {
        return;
    };
    let picture = planet.picture();
    let shown = materials.get(&built.crystal);
    if !changed && shown.is_some_and(|shown| shown.planet == picture) {
        return;
    }
    let still = preferences.graphics.reduce_motion;
    let wanted = CrystalMaterial {
        params: CrystalParams::new(&look, picture.is_some(), still),
        planet: picture,
    };
    if shown.is_some_and(|shown| *shown != wanted)
        && let Some(mut material) = materials.get_mut(&built.crystal)
    {
        *material = wanted;
    }
}
