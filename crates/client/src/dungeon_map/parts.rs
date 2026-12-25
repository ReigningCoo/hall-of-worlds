//! The scene's root, what was last drawn, the materials and the meshes' parts.

use bevy::prelude::*;
use shared::dungeon::Sight;

use super::mesh::{Surface, WallFace};
use super::outlined::OutlinedMeshes;
use super::sight_lines::SurfaceMaterial;

/// The root of everything this view draws, hidden while another view is
/// current.
#[derive(Component)]
pub(super) struct DungeonScene;

/// A piece drawn on its own for a moment (a spell's, a trap's cloud, a bolt
/// of lightning), not under the scene's root but shown and hidden with it.
/// Never given `DungeonScene` itself: what is drawn under the root asks for
/// the only one there is, and stops while there are two.
#[derive(Component)]
pub(super) struct ScenePiece;

/// What was last drawn, for click picking: the combined sight and the solid
/// wall sides.
#[derive(Resource, Default)]
pub struct Shown {
    pub sight: Option<Sight>,
    pub(super) solid_faces: Vec<WallFace>,
    /// Models' outline meshes last built, for `apply_outlined` to put in place.
    pub(super) outlined: Option<OutlinedMeshes>,
    /// Counts the times sight was worked out again, or the level changed.
    pub(super) looks: u64,
    /// Seen mills' sails, which `town::mill` turns.
    pub(super) mills: Vec<super::town::MillSails>,
}

/// The materials of the solid meshes (in `Surface::ALL` order), of the
/// remembered ones and of the see-through walls, so their pictures can
/// follow the theme.
#[derive(Resource)]
pub(super) struct SurfaceMaterials {
    pub(super) solid: Vec<Handle<SurfaceMaterial>>,
    pub(super) memory: Vec<Handle<SurfaceMaterial>>,
    pub(super) see_through: Handle<SurfaceMaterial>,
    /// Of stairs in the way of a viewer, in `Surface::ALL` order.
    pub(super) stairs_through: Vec<Handle<SurfaceMaterial>>,
}

/// The mesh of one kind of surface (floors, solid walls...).
#[derive(Component)]
pub(super) struct SolidPart(pub(super) Surface);

/// The mesh of one kind of surface remembered but out of sight.
#[derive(Component)]
pub(super) struct MemoryPart(pub(super) Surface);

/// The mesh of half see-through walls.
#[derive(Component)]
pub(super) struct SeeThroughPart;

/// The mesh of one kind of surface of stairs in the way of a viewer.
#[derive(Component)]
pub(super) struct StairsThroughPart(pub(super) Surface);

/// A real light for tokens, following `owner`'s `LightSource`.
#[derive(Component)]
pub(super) struct TokenLight {
    pub(super) owner: Entity,
}
