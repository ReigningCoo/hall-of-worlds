//! The patches' material: how wet and how snowy the ground is and the light,
//! for `assets/shaders/site_puddles.wesl` to grow and colour each patch by.

use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

/// Order matches `struct Ground` in the shader (32 bytes, as WebGL 2 needs a
/// multiple of 16).
#[derive(ShaderType, Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct GroundParams {
    /// How wet the ground is, 0 to 1: puddles grow and deepen with it.
    pub(super) wet: f32,
    /// How much snow lies, 0 to 1.
    pub(super) snow: f32,
    pub(super) spare: f32,
    pub(super) spare_2: f32,
    /// `rgb`: what to multiply colours by to look lit (`OutsideLight::lit`).
    pub(super) light: Vec4,
}

impl GroundParams {
    /// Close enough to `other` that drawing it again would look the same.
    pub(super) fn looks_like(&self, other: &Self) -> bool {
        const STEP: f32 = 1.0 / 512.0;
        (self.wet - other.wet).abs() < STEP
            && (self.snow - other.snow).abs() < STEP
            && self.light.abs_diff_eq(other.light, STEP)
    }
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct PuddleMaterial {
    #[uniform(0)]
    pub(super) params: GroundParams,
}

impl Material for PuddleMaterial {
    fn vertex_shader() -> ShaderRef {
        "shaders/site_puddles.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/site_puddles.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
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
        layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let vertex_layout = layout.0.get_layout(&[
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            Mesh::ATTRIBUTE_UV_0.at_shader_location(1),
            Mesh::ATTRIBUTE_UV_1.at_shader_location(2),
        ])?;
        descriptor.vertex.buffers = vec![vertex_layout];
        // Seen from above only, but whichever way a patch's squares wind.
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}
