//! The fog's material (`assets/shaders/fog.wesl`): blended over the scene,
//! reading the fog field's picture, the sight mask and radiance's light.

use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

/// Order matches `struct Fog` in the shader: 64 bytes, as WebGL 2 needs a
/// multiple of 16.
#[derive(ShaderType, Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct FogParams {
    /// The field picture's corner (world `x`, `z`) and one over its size.
    pub(super) field_place: Vec4,
    /// The sight mask's corner and one over its size (`MaskArea`).
    pub(super) mask_place: Vec4,
    /// The player's place (world `x`, `z`), 1 when the fog drifts (0 under
    /// Reduce Motion), 1 when lit by radiance.
    pub(super) viewer: Vec4,
    /// How many slices there are, then where the drawing origin is on the
    /// level (`draw::wisp_shift`), for the wisps; the last unused.
    pub(super) slices: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone, Default)]
pub(super) struct FogMaterial {
    #[uniform(0)]
    pub(super) params: FogParams,
    /// The fog field: a texel a cell.
    #[texture(1)]
    #[sampler(2)]
    pub(super) field: Option<Handle<Image>>,
    /// The sight mask, white in sight.
    #[texture(3)]
    #[sampler(4)]
    pub(super) mask: Option<Handle<Image>>,
    /// Where radiance's light lies (models' place picture: three texels).
    #[texture(5, sample_type = "float", filterable = false)]
    pub(super) place: Option<Handle<Image>>,
    /// Radiance's light, a texel a cascade 0 probe.
    #[texture(6, sample_type = "float", filterable = false)]
    pub(super) light: Option<Handle<Image>>,
}

/// How much nearer the fog is sorted than its middle, in world units: past
/// the size of the area it covers.
const SORT_NEARER: f32 = 2000.0;

impl Material for FogMaterial {
    fn vertex_shader() -> ShaderRef {
        "shaders/fog.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/fog.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    /// Sorted as if this much nearer: one mesh over the whole area, its
    /// middle often further than the marks on the ground it lies over.
    fn depth_bias(&self) -> f32 {
        SORT_NEARER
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
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}
