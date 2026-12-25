//! The Astrolabe's stone: the gates' marble and mithril
//! (`assets/shaders/veins.wesl`), lit where it stands as creatures' models are
//! (`common::ModelsLitBy`), as the Hall's own has its light baked in.

use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

use super::place::Standing;
use crate::common::{ModelsLitBy, Preferences};
use crate::hall_view::VeinParams;

pub(super) type AstrolabeStone = ExtendedMaterial<StandardMaterial, LitVeins>;

/// Order matches `struct LitStone` in `astrolabe_stone.wesl`; whole `vec4`s.
#[derive(ShaderType, Clone, Copy, Debug, PartialEq)]
struct LitVeinParams {
    /// `x`: 1 when lit by radiance.
    on: Vec4,
    veins: VeinParams,
}

#[derive(Asset, AsBindGroup, TypePath, Debug, Clone)]
pub(super) struct LitVeins {
    #[uniform(100)]
    params: LitVeinParams,
    /// Radiance's pictures, as `common::ModelLight`'s.
    #[texture(101, sample_type = "float", filterable = false)]
    place: Option<Handle<Image>>,
    #[texture(102, sample_type = "float", filterable = false)]
    light: Option<Handle<Image>>,
    #[texture(103, sample_type = "float", filterable = false)]
    rays: Option<Handle<Image>>,
}

impl LitVeins {
    fn new(lit_by: &ModelsLitBy, still: bool) -> Self {
        let given = lit_by.0.as_ref();
        Self {
            params: LitVeinParams {
                on: Vec4::new(if given.is_some() { 1.0 } else { 0.0 }, 0.0, 0.0, 0.0),
                veins: VeinParams::whole(still),
            },
            place: given.map(|given| given.place.clone()),
            light: given.map(|given| given.light.clone()),
            rays: given.map(|given| given.rays.clone()),
        }
    }
}

impl MaterialExtension for LitVeins {
    fn fragment_shader() -> ShaderRef {
        "shaders/astrolabe_stone.wesl".into()
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

pub(super) fn stone(lit_by: &ModelsLitBy, still: bool) -> AstrolabeStone {
    AstrolabeStone {
        base: StandardMaterial {
            perceptual_roughness: 0.9,
            ..default()
        },
        extension: LitVeins::new(lit_by, still),
    }
}

/// When what models are lit by changes, or Reduce Motion: the stone's too.
pub(super) fn follow(
    lit_by: Res<ModelsLitBy>,
    preferences: Res<Preferences>,
    standing: Res<Standing>,
    mut materials: ResMut<Assets<AstrolabeStone>>,
) {
    if !lit_by.is_changed() && !preferences.is_changed() {
        return;
    }
    let Some(built) = &standing.0 else {
        return;
    };
    if let Some(mut material) = materials.get_mut(&built.stone) {
        material.extension = LitVeins::new(&lit_by, preferences.graphics.reduce_motion);
    }
}
