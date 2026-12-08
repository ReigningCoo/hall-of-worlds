//! Vertex layouts for models' own pipelines (hull, flash): what each shader reads,
//! and Bevy's joint indices and weights after it on a skinned mesh, read by the
//! shader under `SKINNED` (which Bevy's mesh pipeline sets for such a mesh).

use bevy::mesh::{MeshVertexBufferLayoutRef, VertexAttributeDescriptor, VertexBufferLayout};
use bevy::prelude::*;
use bevy::render::render_resource::SpecializedMeshPipelineError;

/// The layout of these attributes (at their locations), and the joints' at the next
/// two locations when the mesh is skinned.
pub(super) fn vertex_layout(
    layout: &MeshVertexBufferLayoutRef,
    mut attributes: Vec<VertexAttributeDescriptor>,
) -> Result<VertexBufferLayout, SpecializedMeshPipelineError> {
    let next = attributes.len() as u32;
    if layout.0.contains(Mesh::ATTRIBUTE_JOINT_INDEX)
        && layout.0.contains(Mesh::ATTRIBUTE_JOINT_WEIGHT)
    {
        attributes.push(Mesh::ATTRIBUTE_JOINT_INDEX.at_shader_location(next));
        attributes.push(Mesh::ATTRIBUTE_JOINT_WEIGHT.at_shader_location(next + 1));
    }
    Ok(layout.0.get_layout(&attributes)?)
}
