//! What a model's pieces are drawn with while a blow on one place flashes: the
//! whole model a duller red and the place struck the bright one (owner,
//! 2026-11-29), by the vertices' body parts (`assets/shaders/model_flash.wesl`).

use std::collections::HashMap;

use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

use super::FLASH_RED;
use crate::common::{ATTRIBUTE_BODY_PART, FlashArea};

/// The red the rest of a model flashes while the place struck is `FLASH_RED`.
pub(super) const FLASH_DULL: Color = Color::srgb(0.42, 0.08, 0.08);

/// Order matches `struct Flash` in the shader: 80 bytes, a multiple of 16.
#[derive(ShaderType, Clone, Copy, Debug, Default)]
struct FlashParams {
    dull: Vec4,
    bright: Vec4,
    parts: UVec4,
    low: Vec4,
    high: Vec4,
}

/// A model's piece flashing for a blow on one place (`FlashArea`).
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct FlashMaterial {
    #[uniform(0)]
    params: FlashParams,
}

impl FlashMaterial {
    fn new(area: &FlashArea) -> Self {
        let corner = |at: [i32; 3]| Vec4::new(at[0] as f32, at[1] as f32, at[2] as f32, 0.0);
        Self {
            params: FlashParams {
                dull: FLASH_DULL.to_linear().to_vec4(),
                bright: FLASH_RED.to_linear().to_vec4(),
                parts: UVec4::from_array(area.parts),
                low: corner(area.low),
                high: corner(area.high),
            },
        }
    }
}

impl Material for FlashMaterial {
    fn vertex_shader() -> ShaderRef {
        "shaders/model_flash.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/model_flash.wesl".into()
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
        let vertex_layout = super::super::skinned::vertex_layout(
            layout,
            vec![
                Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
                ATTRIBUTE_BODY_PART.at_shader_location(1),
            ],
        )?;
        descriptor.vertex.buffers = vec![vertex_layout];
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

/// One `FlashMaterial` for each place flashed so far, made the first time.
#[derive(Resource, Default)]
pub struct FlashMaterials(HashMap<FlashArea, Handle<FlashMaterial>>);

impl FlashMaterials {
    pub(super) fn of(
        &mut self,
        area: &FlashArea,
        materials: &mut Assets<FlashMaterial>,
    ) -> Handle<FlashMaterial> {
        self.0
            .entry(*area)
            .or_insert_with(|| materials.add(FlashMaterial::new(area)))
            .clone()
    }
}
