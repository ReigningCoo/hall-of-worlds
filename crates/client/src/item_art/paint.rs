//! What every picture's model is painted with (`assets/shaders/picture_paint.wesl`),
//! made from the material its builder gave each part: a few flat tones of its colour
//! with hard edges between them, lit from one side, a glint on what is shiny, and
//! bands of light on metal. It takes no light from the scene.

use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, Face, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

/// Order matches `struct Paint` in the shader: whole `vec4`s, as WebGL 2 needs a
/// multiple of 16 bytes.
#[derive(ShaderType, Clone, Copy, Debug)]
struct PaintParams {
    /// Linear, with how solid it is.
    colour: Vec4,
    /// `x` how much of a metal it is, `y` how rough, `z` 1 to show its colour as it is.
    finish: Vec4,
    /// What it glows with, linear.
    glow: Vec4,
    /// The middle of its picture in the world, and its scale there.
    place: Vec4,
    tune_a: Vec4,
    tune_b: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
#[bind_group_data(PaintKey)]
pub(super) struct PaintMaterial {
    #[uniform(0)]
    params: PaintParams,
    cull: Option<Face>,
    alpha_mode: AlphaMode,
    depth_bias: f32,
}

impl PaintMaterial {
    /// The paint for a part made of this, in a picture whose middle and scale in the
    /// world are `place`.
    pub(super) fn new(made_of: &StandardMaterial, place: Vec4, tune: &super::Tune) -> Self {
        let on = |yes| if yes { 1.0 } else { 0.0 };
        Self {
            params: PaintParams {
                colour: made_of.base_color.to_linear().to_vec4(),
                finish: Vec4::new(
                    made_of.metallic,
                    made_of.perceptual_roughness,
                    on(made_of.unlit),
                    0.0,
                ),
                glow: made_of.emissive.to_vec4(),
                place,
                tune_a: tune.a,
                tune_b: tune.b,
            },
            cull: made_of.cull_mode,
            alpha_mode: made_of.alpha_mode,
            depth_bias: made_of.depth_bias,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct PaintKey {
    cull: Option<Face>,
}

impl From<&PaintMaterial> for PaintKey {
    fn from(material: &PaintMaterial) -> Self {
        Self {
            cull: material.cull,
        }
    }
}

impl Material for PaintMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/picture_paint.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        self.alpha_mode
    }

    fn depth_bias(&self) -> f32 {
        self.depth_bias
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = key.bind_group_data.cull;
        Ok(())
    }
}
