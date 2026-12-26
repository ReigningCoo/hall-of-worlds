//! The gates' stone: white marble with fine veins of mithril through it, drawn
//! by a shader (`assets/shaders/veins.wesl`) from the stone's own
//! coordinates (`stone_coords`), so each gate's veins stay put as it moves.
//! The veins mirror made-up surroundings, so they glint as the camera moves,
//! and slowly by themselves by the shader's own clock: the material changes
//! only when Reduce Motion is turned on or off (stilling that drift). The Hall's
//! gates use the unlit stone (light baked into their colours), the world map's
//! World Gates the lit one. A broken gate's stone is its own (`burn_stone`),
//! burnt out from its veins, eased by the shader too.

use bevy::mesh::VertexAttributeValues;
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

use super::looks::{BrokenLook, BrokenLooks, RESTORING_SECONDS};
use crate::common::Preferences;

/// How fast the two sets of bands the veins mirror drift, in cycles a second:
/// each a whole number of cycles in the hour Bevy's clock wraps at, so they
/// never jump.
const DRIFT: Vec4 = Vec4::new(0.05, 0.03, 0.0, 0.0);

/// A gate's stone.
pub type GateStoneMaterial = ExtendedMaterial<StandardMaterial, Veined>;

/// Order matches `struct Veined` in the shader; whole `vec4`s, as WebGL 2
/// wants uniforms in multiples of 16 bytes.
#[derive(ShaderType, Clone, Copy, Debug, PartialEq)]
pub struct VeinParams {
    /// `x`, `y`: cycles a second (0 still); `z`: 1 for stone that burns black,
    /// with little ash on it; the rest unused.
    params: Vec4,
    /// How burnt out it is, 0 to 1 (`Ease::uniform`).
    burn: Vec4,
    /// `x`: when it began to be restored, `y`: how long that takes (0: it
    /// isn't being), `z`: 1 to do it gently, for Reduce Motion.
    restored: Vec4,
}

/// Mithril veins through the stone, their glints drifting or still.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, PartialEq)]
pub struct Veined {
    #[uniform(100)]
    params: VeinParams,
}

impl VeinParams {
    /// Whole stone's, its glints `still` under Reduce Motion: for materials of
    /// others' own made of it (`assets/shaders/veins.wesl`).
    pub fn whole(still: bool) -> Self {
        Self {
            params: if still { Vec4::ZERO } else { DRIFT },
            burn: Vec4::ZERO,
            restored: Vec4::ZERO,
        }
    }
}

impl Default for Veined {
    fn default() -> Self {
        Self {
            params: VeinParams::whole(false),
        }
    }
}

impl Veined {
    /// A broken gate's, `still` under Reduce Motion.
    fn broken(look: &BrokenLook, still: bool) -> Self {
        let mut veined = Self::default();
        veined.set_still(still);
        veined.params.params.z = 1.0;
        veined.params.burn = look.burn.uniform();
        if let Some(start) = look.restored {
            let gently = if still { 1.0 } else { 0.0 };
            veined.params.restored = Vec4::new(start, RESTORING_SECONDS, gently, 0.0);
        }
        veined
    }

    fn still(&self) -> bool {
        self.params.params.xy() == Vec2::ZERO
    }

    fn set_still(&mut self, still: bool) {
        let drift = if still { Vec4::ZERO } else { DRIFT };
        self.params.params = drift.with_z(self.params.params.z);
    }
}

impl MaterialExtension for Veined {
    fn fragment_shader() -> ShaderRef {
        "shaders/gate_stone.wesl".into()
    }
}

/// The two stones every whole gate shares: unlit for the Hall, lit for the world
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

/// On a gate's stone, given the shared stone (`GateStone`): which Hall gate it
/// is or leads to (`GatePlace::number`), so it is burnt when that is broken.
#[derive(Component, Clone, Copy)]
pub struct GateStoneOf {
    pub place: u32,
    /// Whether it is `GateStone::lit`.
    pub lit: bool,
}

/// Every frame: gives each broken gate a stone of its own, and changes it
/// only when its look sets off somewhere or arrives; whole ones share theirs.
pub(super) fn burn_stone(
    (preferences, looks): (Res<Preferences>, Res<BrokenLooks>),
    shared: Res<GateStone>,
    mut stones: Query<(&GateStoneOf, &mut MeshMaterial3d<GateStoneMaterial>)>,
    mut materials: ResMut<Assets<GateStoneMaterial>>,
) {
    let still = preferences.graphics.reduce_motion;
    for (stone, mut material) in &mut stones {
        let whole = if stone.lit {
            &shared.lit
        } else {
            &shared.unlit
        };
        let Some(look) = looks.get(stone.place) else {
            if material.0 != *whole {
                material.0 = whole.clone();
            }
            continue;
        };
        let wanted = Veined::broken(look, still);
        if material.0 == *whole {
            if let Some(base) = materials.get(whole).map(|whole| whole.base.clone()) {
                material.0 = materials.add(GateStoneMaterial {
                    base,
                    extension: wanted,
                });
            }
        } else if materials
            .get(&material.0)
            .is_some_and(|own| own.extension != wanted)
            && let Some(mut own) = materials.get_mut(&material.0)
        {
            own.extension = wanted;
        }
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

/// How far a vein's place slides for each cell through a stone: a cell in
/// all, so veins are as fine on its sides as on its face.
pub(super) const THROUGH: Vec2 = Vec2::new(0.8, 0.6);

/// Gives a mesh of the gates' stone (the Astrolabe's: a gate's frame has its
/// own, `GateModel`), drawn `scale` times a cell, the coordinates its veins are
/// worked out from, in cells, as its first picture coordinates: across and up
/// it, both sliding along as they go through it (`THROUGH`). Veins then run on
/// round its corners, and lie on its sides and top as they do on its face, not
/// as straight stripes.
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
