//! The markers' material (`assets/shaders/sound_mark.wesl`): unlit, white,
//! facing the camera, blended over everything (never hidden by the ground or
//! walls, as heard sounds aren't), never writing depth. Each marker has its own,
//! made once when it is heard and never changed: the fade and the waveform
//! come from Bevy's clock in the shader (decisions 2026-11-27).

use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

/// Order matches `struct Mark` in the shader; a whole `vec4`, as WebGL 2
/// wants uniforms in multiples of 16 bytes.
#[derive(ShaderType, Clone, Copy, Debug, Default, PartialEq)]
struct MarkParams {
    /// `x`: how strongly it shows, 0 to 1; `y`: Bevy's clock (wrapped) when
    /// heard; `z`: arcs a side; `w`: 1 with Reduce Motion, else 0.
    params: Vec4,
}

/// One sound marker's look.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub(super) struct MarkMaterial {
    #[uniform(0)]
    params: MarkParams,
}

impl MarkMaterial {
    /// A marker showing `strength` (0 to 1) heard at `born` on Bevy's
    /// wrapped clock, with `arcs` a side.
    pub(super) fn new(strength: f32, born: f32, arcs: u32, still: bool) -> Self {
        Self {
            params: MarkParams {
                params: Vec4::new(strength, born, arcs as f32, f32::from(u8::from(still))),
            },
        }
    }
}

impl Material for MarkMaterial {
    fn vertex_shader() -> ShaderRef {
        "shaders/sound_mark.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/sound_mark.wesl".into()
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
        ])?;
        descriptor.vertex.buffers = vec![vertex_layout];
        if let Some(depth) = descriptor.depth_stencil.as_mut() {
            depth.depth_write_enabled = Some(false);
            depth.depth_compare = Some(bevy::render::render_resource::CompareFunction::Always);
        }
        Ok(())
    }
}
