//! The tools' octagonal frame (owner, 2026-11-28: every tool on a crafting
//! panel an octagon of one size): a UI material
//! (`assets/shaders/octagon.wesl`) drawing an octagon filled in one colour
//! with an edge in another, under the icon; a node taller than it is wide
//! (a join of two rows) gets one stretched along its straight sides. Over a
//! step's picture the same shape draws a running process's wash and its
//! fill, cut off at `share` of its width.

use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

/// How wide the edge usually is, in pixels.
pub const EDGE_WIDTH: f32 = 2.0;

/// An octagon behind a node's children: its fill, its edge and how wide that
/// is, and how much of it is drawn from the left (1 for all of it).
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Octagon {
    pub fill: Color,
    pub edge: Color,
    pub width: f32,
    pub share: f32,
}

impl Octagon {
    /// A whole octagon with the usual edge.
    pub fn new(fill: Color, edge: Color) -> Self {
        Self {
            fill,
            edge,
            width: EDGE_WIDTH,
            share: 1.0,
        }
    }
}

/// Order matches `struct Octagon` in the shader; 48 bytes, as WebGL 2 wants
/// uniforms in sixteens.
#[derive(ShaderType, Clone, Copy, Debug, Default)]
struct OctagonParams {
    fill: Vec4,
    edge: Vec4,
    edge_width: f32,
    share: f32,
    unused_b: f32,
    unused_c: f32,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub(super) struct OctagonMaterial {
    #[uniform(0)]
    params: OctagonParams,
}

impl UiMaterial for OctagonMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/octagon.wesl".into()
    }
}

/// Gives each new octagon its material, and a changed one's its new
/// colours (a running fill, every frame). `try_insert`: the rows may be
/// drawn again before it lands.
/// An octagon with its material, if it has one yet.
type WithMaterial<'a> = (
    Entity,
    &'a Octagon,
    Option<&'a MaterialNode<OctagonMaterial>>,
);

pub(super) fn give_octagons(
    new: Query<WithMaterial, Changed<Octagon>>,
    mut materials: ResMut<Assets<OctagonMaterial>>,
    mut commands: Commands,
) {
    for (entity, octagon, has) in &new {
        let colour = |colour: Color| LinearRgba::from(colour).to_vec4();
        let params = OctagonParams {
            fill: colour(octagon.fill),
            edge: colour(octagon.edge),
            edge_width: octagon.width,
            share: octagon.share,
            ..default()
        };
        if let Some(mut material) = has.and_then(|node| materials.get_mut(&node.0)) {
            material.params = params;
            continue;
        }
        let material = materials.add(OctagonMaterial { params });
        commands.entity(entity).try_insert(MaterialNode(material));
    }
}
