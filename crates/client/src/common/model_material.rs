//! What creatures' models (and bags on the ground) are drawn with: the usual lit
//! material, drawn with the see-through things (after every x-ray behind them)
//! while still writing its depth; in sites lit by radiance cascades' light
//! where it stands, by direction, in place of the point lights and ambient
//! (`assets/shaders/model_light.wesl`; radiance cascades plan PR 4).

use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{
    ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

/// A piece of a creature's model (`TokenModel`). Its base must be `AlphaMode::Blend`
/// (`model_material`) so it is drawn after everything solid, sorted with the
/// see-through things: the x-ray of what stands behind it (a bag, stairs, another
/// creature) is then drawn first and covered, instead of painting over it. Bags
/// on the ground use it solid (`lit_material`), for the light alone.
pub type ModelMaterial = ExtendedMaterial<StandardMaterial, ModelLight>;

/// Turns a blended material back into a solid one that writes its depth, as it is
/// whole (alpha 1): pieces of one model, sorted together, still hide each other right.
/// While radiance lights the level (`set_radiance`), the shader takes its light
/// from radiance's textures instead of Bevy's lights.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
pub struct ModelLight {
    #[uniform(100)]
    pub params: ModelLightParams,
    /// Where radiance's light lies (`dungeon_map`'s `ModelPlace`), the
    /// sky's light and what the sun's shadows take from it: four texels.
    #[texture(101, sample_type = "float", filterable = false)]
    pub place: Option<Handle<Image>>,
    /// Radiance's light, a texel a cascade 0 probe.
    #[texture(102, sample_type = "float", filterable = false)]
    pub light: Option<Handle<Image>>,
    /// Cascade 0's atlas of directions.
    #[texture(103, sample_type = "float", filterable = false)]
    pub rays: Option<Handle<Image>>,
}

/// 16 bytes, as WebGL 2 needs a multiple of 16: `x` 1 when lit by radiance,
/// otherwise `yzw` the least light it takes (`set_fill`).
#[derive(ShaderType, Clone, Copy, Debug, Default, PartialEq)]
pub struct ModelLightParams {
    pub on: Vec4,
}

/// The textures a model reads radiance from, all at once: `None` lights it by
/// Bevy's lights as before.
#[derive(Clone, Debug, PartialEq)]
pub struct ModelRadiance {
    pub place: Handle<Image>,
    pub light: Handle<Image>,
    pub rays: Handle<Image>,
}

/// What models are lit by now, for materials of others' own lit the same way
/// (`astrolabe`'s stone). It changes when radiance's pictures are only made
/// again too, as what reads them must then be bound again.
#[derive(Resource, Default)]
pub struct ModelsLitBy(pub Option<ModelRadiance>);

impl ModelLight {
    /// What it is lit by now, as `set_radiance` was given it.
    pub fn radiance(&self) -> Option<ModelRadiance> {
        if self.params.on.x < 0.5 {
            return None;
        }
        Some(ModelRadiance {
            place: self.place.clone()?,
            light: self.light.clone()?,
            rays: self.rays.clone()?,
        })
    }

    /// The least light it takes while Bevy's lights light it, linear RGB.
    pub fn fill(&self) -> Vec3 {
        let on = self.params.on;
        Vec3::new(on.y, on.z, on.w)
    }

    /// Sets `fill`: the world map's figures' (`world_map::figure_light`).
    pub fn set_fill(&mut self, fill: Vec3) {
        self.params.on = Vec4::new(self.params.on.x, fill.x, fill.y, fill.z);
    }

    /// Lights the piece by radiance, or by Bevy's lights again (`None`).
    pub fn set_radiance(&mut self, radiance: Option<&ModelRadiance>) {
        self.params.on.x = f32::from(u8::from(radiance.is_some()));
        self.place = radiance.map(|given| given.place.clone());
        self.light = radiance.map(|given| given.light.clone());
        self.rays = radiance.map(|given| given.rays.clone());
    }
}

impl MaterialExtension for ModelLight {
    fn fragment_shader() -> ShaderRef {
        "shaders/model_light.wesl".into()
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(
        _pipeline: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if let Some(depth) = descriptor.depth_stencil.as_mut() {
            depth.depth_write_enabled = Some(true);
        }
        if let Some(target) = descriptor
            .fragment
            .as_mut()
            .and_then(|fragment| fragment.targets.first_mut())
            .and_then(Option::as_mut)
        {
            target.blend = None;
        }
        Ok(())
    }
}

/// A model's piece made of this.
pub fn model_material(base: StandardMaterial) -> ModelMaterial {
    ModelMaterial {
        base: StandardMaterial {
            alpha_mode: AlphaMode::Blend,
            ..base
        },
        extension: ModelLight::default(),
    }
}

/// A solid thing lit as models are (bags on the ground), drawn with the solid
/// things.
pub fn lit_material(base: StandardMaterial) -> ModelMaterial {
    ModelMaterial {
        base,
        extension: ModelLight::default(),
    }
}
