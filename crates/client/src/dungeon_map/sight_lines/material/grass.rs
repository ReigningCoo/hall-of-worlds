//! Grass blades on the surface material: the same fragment stage as every
//! surface (cut by the sight mask, lit by radiance), with a vertex stage of
//! their own (`assets/shaders/grass.wesl`) that thins blades with the
//! camera's distance. Only materials with grass on take it (`SightMaskKey`).

use std::sync::OnceLock;

use bevy::mesh::{MeshVertexAttribute, MeshVertexBufferLayoutRef, VertexBufferLayout};
use bevy::prelude::*;
use bevy::render::render_resource::{
    RenderPipelineDescriptor, SpecializedMeshPipelineError, VertexFormat,
};
use bevy::shader::Shader;

use super::SightMask;

/// Grass's vertex stage, loaded once (`load_grass_vertex`): a material's
/// pipeline is specialised without the asset server, so it is kept here.
static GRASS_VERTEX: OnceLock<Handle<Shader>> = OnceLock::new();

/// Loads grass's vertex stage, before any grass material is drawn.
pub fn load_grass_vertex(asset_server: &AssetServer) {
    GRASS_VERTEX.get_or_init(|| asset_server.load("shaders/grass.wesl"));
}

/// Grass's vertex stage, once loaded.
pub(super) fn grass_vertex() -> Option<Handle<Shader>> {
    GRASS_VERTEX.get().cloned()
}

/// Each blade vertex's root (drawn world units), so a blade thins whole.
pub const ATTRIBUTE_GRASS_ROOT: MeshVertexAttribute =
    MeshVertexAttribute::new("GrassRoot", 0x6772_6173_7372, VertexFormat::Float32x3);

/// The blades' vertices as `grass.wesl` reads them: place, normal, height
/// share and rank, facing, colour and root.
pub(super) fn blade_layout(
    layout: &MeshVertexBufferLayoutRef,
) -> Result<VertexBufferLayout, SpecializedMeshPipelineError> {
    Ok(layout.0.get_layout(&[
        Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
        Mesh::ATTRIBUTE_NORMAL.at_shader_location(1),
        Mesh::ATTRIBUTE_UV_0.at_shader_location(2),
        Mesh::ATTRIBUTE_UV_1.at_shader_location(3),
        Mesh::ATTRIBUTE_COLOR.at_shader_location(5),
        ATTRIBUTE_GRASS_ROOT.at_shader_location(8),
    ])?)
}

/// Draws grass solid, though it is sorted with see-through things (to come
/// after the x-rays, `view3d::AFTER_XRAYS`): as the colour it is, writing
/// depth, that sort order not taken for a depth bias.
pub(super) fn draw_solid(descriptor: &mut RenderPipelineDescriptor) {
    if let Some(depth) = descriptor.depth_stencil.as_mut() {
        depth.depth_write_enabled = Some(true);
        depth.bias = default();
    }
    let targets = descriptor.fragment.iter_mut().flat_map(|f| &mut f.targets);
    for target in targets.flatten() {
        target.blend = None;
    }
}

/// How blades thin as the camera draws away: all drawn nearer than `near`
/// world units, only `least` of them (by each blade's rank) from `far` on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GrassThinning {
    pub near: f32,
    pub far: f32,
    pub least: f32,
}

impl SightMask {
    /// Draws the surface as grass blades thinning by `thinning`.
    pub fn set_grass(&mut self, thinning: GrassThinning) {
        self.params.grass = Vec4::new(1.0, thinning.near, thinning.far, thinning.least);
    }
}
