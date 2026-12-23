//! What a void creature's model is drawn with (`common::VoidSkin`): jet black, lit
//! by nothing, with faint stars fixed to its skin and a dim edge that give it a
//! little shape (`assets/shaders/void_skin.wesl`). Nothing in it moves but the
//! creature, so Reduce Motion has nothing to still. The outline, x-ray, flash and
//! shadow are any model's.

use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

/// Whether what a void creature wears and holds is void too; if not, only its body
/// is, and its things are drawn as they are.
const WEARS_VOID: bool = true;

/// How bright the brightest stars are, and the edge.
const STARS: f32 = 0.7;
const EDGE: f32 = 1.0;

/// 16 bytes, as WebGL 2 needs a multiple of 16. `look`: `x` the brightest stars'
/// brightness, `y` the edge's.
#[derive(ShaderType, Clone, Copy, Debug, Default)]
struct VoidParams {
    look: Vec4,
}

/// A void creature's piece, whatever it is made of.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct VoidMaterial {
    #[uniform(0)]
    params: VoidParams,
}

impl Material for VoidMaterial {
    fn vertex_shader() -> ShaderRef {
        "shaders/void_skin.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/void_skin.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        // Sorted with the see-through things, as the model's own pieces
        // (`common::ModelMaterial`), and made solid again below.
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
        let vertex_layout = super::skinned::vertex_layout(
            layout,
            vec![
                Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
                Mesh::ATTRIBUTE_NORMAL.at_shader_location(1),
            ],
        )?;
        descriptor.vertex.buffers = vec![vertex_layout];
        // Some of what is worn is thin, seen from both sides (tack).
        descriptor.primitive.cull_mode = None;
        // As `common::ModelLight`: whole, writing its depth, not blended.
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

/// The one material every void creature shares, and what of one it covers.
#[derive(Resource)]
pub struct VoidMaterials {
    pub(super) stars: Handle<VoidMaterial>,
    /// `WEARS_VOID`.
    pub(super) worn: bool,
}

impl FromWorld for VoidMaterials {
    fn from_world(world: &mut World) -> Self {
        let params = VoidParams {
            look: Vec4::new(STARS, EDGE, 0.0, 0.0),
        };
        let mut materials = world.resource_mut::<Assets<VoidMaterial>>();
        Self {
            stars: materials.add(VoidMaterial { params }),
            worn: WEARS_VOID,
        }
    }
}
