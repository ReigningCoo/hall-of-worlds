//! The gates' stone: white marble with fine veins of mithril through it, drawn
//! by a shader (`assets/shaders/gate_stone.wesl`) from the stone's own
//! coordinates (`stone_coords`), so each gate's veins stay put as it moves.
//! The veins mirror made-up surroundings, so they glint as the camera moves,
//! and slowly by themselves by the shader's own clock: the material changes
//! only when Reduce Motion is turned on or off (stilling that drift). The Hall's gates use the unlit stone (light baked into
//! their colours), the world map's World Gates the lit one.

use bevy::mesh::VertexAttributeValues;
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

use crate::common::Preferences;

/// How fast the two sets of bands the veins mirror drift, in cycles a second:
/// each a whole number of cycles in the hour Bevy's clock wraps at, so they
/// never jump.
const DRIFT: Vec4 = Vec4::new(0.05, 0.03, 0.0, 0.0);

/// A gate's stone.
pub type GateStoneMaterial = ExtendedMaterial<StandardMaterial, Veined>;

/// Order matches `struct Veined` in the shader; a whole `vec4`, as WebGL 2
/// wants uniforms in multiples of 16 bytes.
#[derive(ShaderType, Clone, Copy, Debug, PartialEq)]
struct VeinParams {
    /// `x`, `y`: cycles a second (0 still); the rest unused.
    params: Vec4,
}

/// Mithril veins through the stone, their glints drifting or still.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone)]
pub struct Veined {
    #[uniform(100)]
    params: VeinParams,
}

impl Default for Veined {
    fn default() -> Self {
        Self {
            params: VeinParams { params: DRIFT },
        }
    }
}

impl Veined {
    fn still(&self) -> bool {
        self.params.params == Vec4::ZERO
    }

    fn set_still(&mut self, still: bool) {
        self.params.params = if still { Vec4::ZERO } else { DRIFT };
    }
}

impl MaterialExtension for Veined {
    fn fragment_shader() -> ShaderRef {
        "shaders/gate_stone.wesl".into()
    }
}

/// The two stones every gate shares: unlit for the Hall, lit for the world
/// map.
#[derive(Resource)]
pub struct GateStone {
    unlit: Handle<GateStoneMaterial>,
    lit: Handle<GateStoneMaterial>,
}

impl GateStone {
    /// The Hall's (and the wilderness's): light baked into the colours.
    pub(super) fn unlit(&self) -> Handle<GateStoneMaterial> {
        self.unlit.clone()
    }

    /// The world map's, lit by its suns as pois are.
    pub fn lit(&self) -> Handle<GateStoneMaterial> {
        self.lit.clone()
    }
}

impl FromWorld for GateStone {
    fn from_world(world: &mut World) -> Self {
        let mut materials = world.resource_mut::<Assets<GateStoneMaterial>>();
        let mut stone = |base| {
            materials.add(GateStoneMaterial {
                base,
                extension: Veined::default(),
            })
        };
        Self {
            unlit: stone(StandardMaterial {
                unlit: true,
                ..default()
            }),
            // As pois' own (`world_map`'s `PoiMeshes`).
            lit: stone(StandardMaterial {
                perceptual_roughness: 0.9,
                ..default()
            }),
        }
    }
}

/// How far a vein's place slides for each cell through the slab: a cell in
/// all, so veins are as fine on the slab's sides as on its face.
const THROUGH: Vec2 = Vec2::new(0.8, 0.6);

/// Gives a gate's mesh, drawn `scale` times a cell, the coordinates its veins
/// are worked out from, in cells, as its first picture coordinates: across and
/// up the frame, both sliding along as they go through it (`THROUGH`). Veins
/// then run on round the slab's corners, and lie on its sides and top as they
/// do on its face, not as straight stripes.
pub fn stone_coords(mut mesh: Mesh, scale: f32) -> Mesh {
    let coords: Vec<[f32; 2]> = match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
        Some(VertexAttributeValues::Float32x3(positions)) => positions
            .iter()
            .map(|&[x, y, z]| ((Vec2::new(x, y) + THROUGH * z) / scale).to_array())
            .collect(),
        _ => return mesh,
    };
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, coords);
    mesh
}

/// When Reduce Motion is turned on or off, the glints still or drift again.
/// Nothing is written while it stays the same.
pub(super) fn follow_motion(
    preferences: Res<Preferences>,
    stone: Res<GateStone>,
    mut materials: ResMut<Assets<GateStoneMaterial>>,
) {
    if !preferences.is_changed() {
        return;
    }
    let still = preferences.graphics.reduce_motion;
    for handle in [&stone.unlit, &stone.lit] {
        if materials
            .get(handle)
            .is_some_and(|m| m.extension.still() != still)
            && let Some(mut material) = materials.get_mut(handle)
        {
            material.extension.set_still(still);
        }
    }
}

#[cfg(test)]
mod tests;
