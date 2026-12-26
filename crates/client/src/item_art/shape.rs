//! The shape of what a page's models show, drawn beside them for the lines inside
//! pictures (`edge.rs`): which way each pixel faces, how near it is, and which of its
//! picture's materials it is (`assets/shaders/picture_shape.wesl`). An ordinary colour
//! image and not the camera's depth or normals, which WebGL 2 can't be relied on for.

use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, Face, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

/// Order matches `struct Shape` in the shader.
#[derive(ShaderType, Clone, Copy, Debug)]
struct ShapeParams {
    /// The middle of its picture in the world, and its scale there.
    place: Vec4,
    /// `x`: which of its picture's materials it is, 1 to 255.
    made_of: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
#[bind_group_data(ShapeKey)]
pub(super) struct ShapeMaterial {
    #[uniform(0)]
    params: ShapeParams,
    cull: Option<Face>,
}

impl ShapeMaterial {
    /// For a part made of the `number`th material of its picture, or nothing for one
    /// that is seen through, or is the far side of glass or a gem: what is behind it
    /// or in it is what has a shape.
    pub(super) fn new(made_of: &StandardMaterial, number: usize, place: Vec4) -> Option<Self> {
        let far_side = made_of.double_sided && made_of.cull_mode == Some(Face::Front);
        if made_of.alpha_mode != AlphaMode::Opaque || far_side {
            return None;
        }
        Some(Self {
            params: ShapeParams {
                place,
                made_of: Vec4::new((number % 255 + 1) as f32, 0.0, 0.0, 0.0),
            },
            cull: made_of.cull_mode,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct ShapeKey {
    cull: Option<Face>,
}

impl From<&ShapeMaterial> for ShapeKey {
    fn from(material: &ShapeMaterial) -> Self {
        Self {
            cull: material.cull,
        }
    }
}

impl Material for ShapeMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/picture_shape.wesl".into()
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
