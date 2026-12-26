//! Creatures as 3D models for the maps: the same builders as their pictures, in
//! millimetres at their real sizes, kept by look so a look is built once. Skinned:
//! every vertex weighted to the joints of the model's rig, so it can be posed.

mod bones;
mod coils;

pub(super) use bones::{BodyPart, Bones};
mod mesh;
mod pieces;

pub(super) use pieces::Bends;
mod posture;
mod rig;
mod struck;
mod unused;
mod weights;

use std::collections::HashMap;
use std::sync::Arc;

use bevy::mesh::skinning::SkinnedMeshInverseBindposes;
use bevy::prelude::*;

use super::Look;
use crate::common::{ModelMaterial, ModelMeshes, TokenModel, model_material};
use mesh::Moves;
use unused::Kept;
pub(super) use unused::{LOOK_EVERY, drop_unused_models};

/// The creature models built, by look: the same outfit is built once, and a changed
/// one is a new look. One nothing shows any more is dropped after a while
/// (`unused.rs`).
#[derive(Resource, Default)]
pub struct CreatureModels {
    built: HashMap<Look, Kept>,
}

impl CreatureModels {
    /// The model of a creature looking like this (`character_look`, `morph_look`),
    /// built now if it hasn't been; `None` for a look that isn't a body.
    pub fn model(
        &mut self,
        look: &Look,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<ModelMaterial>,
        binds: &mut Assets<SkinnedMeshInverseBindposes>,
    ) -> Option<TokenModel> {
        if let Some(kept) = self.built.get(look) {
            return Some(kept.model.clone());
        }
        let built = pieces::pieces(look)?;
        let rig = rig::rig_of(&built.layout);
        let weigher = weights::Weigher::of(&rig, &built.layout, built.grips);
        let bones = bones::Bones::of(&built.layout);
        let struck = struck::struck_areas(&built.layout);
        let held = match look {
            Look::Character { worn, .. } => super::held::wields(worn),
            _ => Vec::new(),
        };
        let bounds = mesh::bounds_of(
            built
                .pieces
                .iter()
                .flat_map(|piece| &piece.shaped.triangles),
        );
        let mut parts = Vec::new();
        let mut hull = Vec::new();
        let (mut height, mut reach) = (0.0_f32, 0.0_f32);
        for piece in &built.pieces {
            for corner in piece.shaped.corners() {
                height = height.max(corner.y);
                reach = reach.max(Vec2::new(corner.x, corner.z).length());
            }
            // Held, slung and hung things move with one joint, whole.
            let moves = match piece.bends {
                pieces::Bends::ByPlace => Moves::ByPlace,
                pieces::Bends::Body => Moves::Body,
                pieces::Bends::Arms => Moves::Arms,
                pieces::Bends::With(part) => rig.joint_of(part).map_or(Moves::ByPlace, Moves::With),
            };
            parts.push((
                meshes.add(mesh::part_mesh(
                    &piece.shaped,
                    moves,
                    &bones,
                    &weigher,
                    bounds,
                )),
                materials.add(model_material(piece.material.clone())),
            ));
            hull.push(mesh::Covering {
                triangles: &piece.shaped.triangles,
                moves,
                shares: &piece.shaped.shares,
                normals: &piece.shaped.normals,
            });
        }
        let skin = [(&built.skin, Moves::ByPlace), (&built.arms, Moves::Arms)].map(
            |(triangles, moves)| mesh::Covering {
                triangles,
                moves,
                shares: &[],
                normals: &[],
            },
        );
        let model = TokenModel(Arc::new(ModelMeshes {
            parts,
            body_parts: built.body,
            hull: meshes.add(mesh::hull_mesh(&hull, &weigher, bounds)),
            skin: meshes.add(mesh::hull_mesh(&skin, &weigher, bounds)),
            binds: binds.add(SkinnedMeshInverseBindposes::from(rig.inverse_binds())),
            rig,
            span: span_of(&built.skin, bounds),
            height,
            reach,
            struck,
            held,
        }));
        self.built.insert(look.clone(), Kept::new(model.clone()));
        Some(model)
    }

    /// How many looks have been built.
    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.built.len()
    }
}

/// The lowest and highest corner of a body's skin and of all it is drawn with.
fn span_of(skin: &[super::body::Triangle], [low, high, _]: mesh::Bounds) -> [Vec3; 2] {
    (skin.iter().flatten()).fold([low, high], |[low, high], corner| {
        [low.min(*corner), high.max(*corner)]
    })
}

/// A kind's rig at its usual size, for other modules' tests.
#[cfg(test)]
pub(crate) fn rig_for_tests(kind: shared::creature::CreatureKind) -> crate::common::Rig {
    rig::rig_of(&shared::body::Layout::at_size(kind).expect("a body"))
}

/// The rig of any layout, for tests (a body no kind has yet).
#[cfg(test)]
pub(crate) fn rig_of_layout_for_tests(layout: &shared::body::Layout) -> crate::common::Rig {
    rig::rig_of(layout)
}

#[cfg(test)]
mod hem_tests;
#[cfg(test)]
mod memory_tests;
#[cfg(test)]
mod skinning_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod waist_tests;
