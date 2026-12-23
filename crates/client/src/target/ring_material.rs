//! The target ring's material (`assets/shaders/target_ring.wesl`): the ring
//! drawn on the ground's own triangles, turning by Bevy's clock in the
//! shader, so it only changes when the target's size or Reduce Motion does.

use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

use super::ring::Ring;
use crate::view3d::AFTER_XRAYS;

/// Order matches `struct Ring` in the shader; whole `vec4`s, as WebGL 2
/// wants uniforms in multiples of 16 bytes.
#[derive(ShaderType, Clone, Copy, Debug, Default, PartialEq)]
struct RingParams {
    /// `Ring::uniform`.
    ring: Vec4,
    /// `x`: 1 with Reduce Motion (still), else 0.
    motion: Vec4,
}

/// The ring's look.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone, Default)]
pub(super) struct RingMaterial {
    #[uniform(0)]
    params: RingParams,
}

impl RingMaterial {
    pub(super) fn new(ring: Ring, still: bool) -> Self {
        Self {
            params: RingParams {
                ring: ring.uniform(),
                motion: Vec4::new(f32::from(u8::from(still)), 0.0, 0.0, 0.0),
            },
        }
    }
}

impl Material for RingMaterial {
    fn vertex_shader() -> ShaderRef {
        "shaders/target_ring.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/target_ring.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    /// Before all else see-through on the ground: it writes depth, so the
    /// soft patches and floors' blends under it never darken it, while
    /// creatures, water and see-through walls are drawn over it.
    fn depth_bias(&self) -> f32 {
        AFTER_XRAYS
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
        ])?;
        descriptor.vertex.buffers = vec![vertex_layout];
        if let Some(depth) = descriptor.depth_stencil.as_mut() {
            depth.depth_write_enabled = Some(true);
            // `depth_bias` is only for sorting.
            depth.bias = default();
        }
        Ok(())
    }
}
