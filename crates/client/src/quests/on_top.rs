//! What the markers' signs are drawn with: unlit, in their vertices' colours,
//! over everything (walls, roofs, hills), as the interface was before them. It
//! is see-through (blended) so it is drawn after everything solid, sorted last
//! of all by its depth bias, and its depth test always passes without writing
//! depth, so later signs simply cover earlier ones.

use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{
    ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, CompareFunction, RenderPipelineDescriptor, SpecializedMeshPipelineError,
};

/// The markers' material.
pub(super) type OnTopMaterial = ExtendedMaterial<StandardMaterial, OnTop>;

/// Sorts after every other see-through thing (x-rays sort first at -20,000).
const LAST: f32 = 1_000_000.0;

/// Turns the depth test off for a blended material.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
pub(super) struct OnTop {}

impl MaterialExtension for OnTop {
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
            depth.depth_compare = Some(CompareFunction::Always);
            depth.depth_write_enabled = Some(false);
            // The depth bias is only for sorting.
            depth.bias = default();
        }
        Ok(())
    }
}

/// The one material every sign is drawn with: its colours are its mesh's.
pub(super) fn on_top() -> OnTopMaterial {
    OnTopMaterial {
        base: StandardMaterial {
            base_color: Color::WHITE,
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            cull_mode: None,
            depth_bias: LAST,
            fog_enabled: false,
            ..default()
        },
        extension: OnTop {},
    }
}
