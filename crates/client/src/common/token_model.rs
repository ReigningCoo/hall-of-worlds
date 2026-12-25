//! A creature's 3D model, shown standing on its token in place of its icon.

use std::sync::Arc;

use bevy::mesh::{MeshVertexAttribute, VertexFormat};
use bevy::prelude::*;
use shared::body::Side;
use shared::hit_location::PartKind;

mod posture;
pub mod rig;
pub mod wield;
pub use rig::Rig;
use wield::Wield;

/// On every vertex of a creature model's parts: the part of the body it is on
/// (`item_art`'s `BodyPart` numbers, the bone nearest a triangle's middle), read by
/// the hit's flash. Skinning weighs vertices by Bevy's own joint attributes.
pub const ATTRIBUTE_BODY_PART: MeshVertexAttribute =
    MeshVertexAttribute::new("Vertex_BodyPart", 0x484f_5701, VertexFormat::Uint32);

/// A 3D model shown standing on an entity's token in place of its `Icon` (a creature,
/// as it is dressed). Made by `item_art`, kept by its look, so creatures that look the
/// same share one; `view3d` draws it. Cheap to clone.
#[derive(Component, Clone, Debug)]
pub struct TokenModel(pub Arc<ModelMeshes>);

impl PartialEq for TokenModel {
    /// The same model, not merely one that looks alike.
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

/// The meshes of a model, in millimetres, standing on the ground at the origin with
/// its front towards +z (its left towards +x), in its rest pose. Each vertex of
/// `parts` carries the body part it is on (`item_art`'s `Vertex_BodyPart`, for the
/// flash), and every mesh's vertices the joints of `rig` they move with (Bevy's
/// joint indices and weights): each token showing it is skinned with joints of its
/// own (`view3d`).
#[derive(Debug)]
pub struct ModelMeshes {
    /// Each piece in what it is made of.
    pub parts: Vec<(Handle<Mesh>, Handle<super::ModelMaterial>)>,
    /// How many of `parts`, from the first, are the creature's own body (its skin,
    /// hair, feathers and face): the rest are what it wears and holds.
    pub body_parts: usize,
    /// Its skeleton, and what takes its points into each joint's own space at rest
    /// (one asset for every token showing it).
    pub rig: Rig,
    pub binds: Handle<bevy::mesh::skinning::SkinnedMeshInverseBindposes>,
    /// All of it as one surface with smooth normals, to grow for the outline.
    pub hull: Handle<Mesh>,
    /// The body's own skin alone, the same way, for the x-ray: its outline round the
    /// body, not round every piece worn.
    pub skin: Handle<Mesh>,
    /// The lowest and highest corner of all of it at rest, worn things too, in
    /// millimetres (its meshes can't be asked: only the graphics card keeps them).
    pub span: [Vec3; 2],
    /// How tall it stands and how far it reaches from its middle, in millimetres.
    pub height: f32,
    pub reach: f32,
    /// Where each place a blow can land is on it (`shared::hit_location`), for the
    /// flash of a hit there.
    pub struck: Vec<(PartKind, Option<Side>, FlashArea)>,
    /// What it holds in each hand, for its swings (`animation`).
    pub held: Vec<Wield>,
}

impl ModelMeshes {
    /// Where a blow on this place and side lands: every place of it the model has
    /// together (a spider's legs on one side, a taur's two chests), `None` if none.
    pub fn struck_area(&self, part: PartKind, side: Option<Side>) -> Option<FlashArea> {
        self.struck
            .iter()
            .filter(|(kind, on, _)| *kind == part && *on == side)
            .map(|(.., area)| *area)
            .reduce(FlashArea::with)
    }
}

/// A part of a model, to draw in the hit's red while the rest flashes duller: the
/// vertices tagged with one of `parts` (bits by `item_art`'s `Vertex_BodyPart`)
/// inside the box from `low` to `high`, in the model's millimetres.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FlashArea {
    pub parts: [u32; 4],
    pub low: [i32; 3],
    pub high: [i32; 3],
}

impl FlashArea {
    /// Everything that is in either, as one box round both.
    pub fn with(self, other: Self) -> Self {
        Self {
            parts: std::array::from_fn(|i| self.parts[i] | other.parts[i]),
            low: std::array::from_fn(|i| self.low[i].min(other.low[i])),
            high: std::array::from_fn(|i| self.high[i].max(other.high[i])),
        }
    }
}
