//! The gates' stone: white marble with thin veins of mithril through it, drawn
//! by a shader (`assets/shaders/gate_stone.wesl`) from the stone's own
//! coordinates (`stone_coords`), so each gate's veins stay put as it moves.
//! The veins are solid, but a brightness flows along them by the shader's own
//! clock, so the material changes only when Reduce Motion is turned on or off
//! (stilling them). The Hall's gates use the unlit stone (light baked into
//! their colours), the world map's World Gates the lit one.

use bevy::mesh::VertexAttributeValues;
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

use crate::common::Preferences;

/// How fast the brightness flows along the veins, in cycles a second: a whole
/// number of cycles in the hour Bevy's clock wraps at, so it never jumps.
const FLOW: f32 = 0.25;

/// A gate's stone.
pub type GateStoneMaterial = ExtendedMaterial<StandardMaterial, Veined>;

/// Order matches `struct Veined` in the shader; a whole `vec4`, as WebGL 2
/// wants uniforms in multiples of 16 bytes.
#[derive(ShaderType, Clone, Copy, Debug, PartialEq)]
struct VeinParams {
    /// `x`: cycles a second (0 still); the rest unused.
    params: Vec4,
}

/// Mithril veins through the stone, flowing or still.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone)]
pub struct Veined {
    #[uniform(100)]
    params: VeinParams,
}

impl Default for Veined {
    fn default() -> Self {
        Self {
            params: VeinParams {
                params: Vec4::new(FLOW, 0.0, 0.0, 0.0),
            },
        }
    }
}

impl Veined {
    fn still(&self) -> bool {
        self.params.params.x == 0.0
    }

    fn set_still(&mut self, still: bool) {
        self.params.params.x = if still { 0.0 } else { FLOW };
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

/// Gives a gate's mesh, drawn `scale` times a cell, the coordinates its veins
/// are worked out from: across and up the frame, in cells, as its first
/// picture coordinates. Through the frame they don't change, so a vein runs
/// straight through the slab, as in real marble.
pub fn stone_coords(mut mesh: Mesh, scale: f32) -> Mesh {
    let coords: Vec<[f32; 2]> = match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
        Some(VertexAttributeValues::Float32x3(positions)) => positions
            .iter()
            .map(|[x, y, _]| [x / scale, y / scale])
            .collect(),
        _ => return mesh,
    };
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, coords);
    mesh
}

/// When Reduce Motion is turned on or off, the veins still or flow again.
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
