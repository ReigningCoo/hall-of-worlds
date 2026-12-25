//! The layers meshes are built in: solid, see-through, remembered.

use bevy::prelude::*;

use super::super::mesh::{Builder, Surface, WallFace};
use super::super::outlined::Outlined;
use super::super::town::MillSails;

/// Which set of meshes something is drawn into.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    /// Solid and lit.
    Solid,
    /// Half see-through and lit: faces turned away from the camera.
    SeeThrough,
    /// Sepia: out of sight, remembered.
    Memory,
}

/// The meshes being built, by layer and surface.
pub struct Layers {
    pub solid: Vec<Builder>,
    pub memory: Vec<Builder>,
    /// What stands in the way of a viewer (stairs, town buildings, and walls
    /// until `mesh::cutaway` makes them solid), by surface.
    pub stairs_through: Vec<Builder>,
    /// The solid wall faces, which block clicks.
    pub solid_faces: Vec<WallFace>,
    /// Models' outlines, and what shows of them through what hides them.
    pub outlined: Outlined,
    /// Seen mills' sails, turned in a mesh of their own (`town::mill`).
    pub(in crate::dungeon_map) mills: Vec<MillSails>,
}

impl Default for Layers {
    /// Nothing built yet: every mesh empty.
    fn default() -> Self {
        let empty = || Surface::ALL.iter().map(|_| Builder::default()).collect();
        Self {
            solid: empty(),
            memory: empty(),
            stairs_through: empty(),
            solid_faces: Vec::new(),
            outlined: Outlined::default(),
            mills: Vec::new(),
        }
    }
}

impl Layers {
    pub(in crate::dungeon_map) fn builder(
        &mut self,
        layer: Layer,
        surface: Surface,
    ) -> &mut Builder {
        match layer {
            Layer::Solid => &mut self.solid[surface.index()],
            Layer::Memory => &mut self.memory[surface.index()],
            Layer::SeeThrough => &mut self.stairs_through[surface.index()],
        }
    }
}
