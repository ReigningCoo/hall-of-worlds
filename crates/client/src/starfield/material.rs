//! The starfield's material (`assets/shaders/starfield.wesl`): unlit, opaque,
//! seen from inside the sphere, drawn at the far plane and never writing
//! depth, so everything else covers it.

use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

/// How many of the grid's squares hold a star, as a share of the shader's
/// own: 1 as written there.
const DENSITY: f32 = 1.0;
/// How bright the brightest stars are: faint.
const BRIGHTNESS: f32 = 0.55;

/// Order matches `struct Stars` in the shader; a whole `vec4`, as WebGL 2
/// wants uniforms in multiples of 16 bytes.
#[derive(ShaderType, Clone, Copy, Debug, Default, PartialEq)]
struct StarParams {
    /// `x`: density, `y`: brightness; the rest unused.
    params: Vec4,
}

/// Stars by direction from the camera.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub(super) struct StarfieldMaterial {
    #[uniform(0)]
    params: StarParams,
}

impl Default for StarfieldMaterial {
    fn default() -> Self {
        Self {
            params: StarParams {
                params: Vec4::new(DENSITY, BRIGHTNESS, 0.0, 0.0),
            },
        }
    }
}

impl Material for StarfieldMaterial {
    fn vertex_shader() -> ShaderRef {
        "shaders/starfield.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/starfield.wesl".into()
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
        let vertex_layout = layout
            .0
            .get_layout(&[Mesh::ATTRIBUTE_POSITION.at_shader_location(0)])?;
        descriptor.vertex.buffers = vec![vertex_layout];
        // Seen from inside.
        descriptor.primitive.cull_mode = None;
        if let Some(depth) = descriptor.depth_stencil.as_mut() {
            depth.depth_write_enabled = Some(false);
        }
        Ok(())
    }
}
