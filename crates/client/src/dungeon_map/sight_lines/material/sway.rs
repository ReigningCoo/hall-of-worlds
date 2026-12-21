//! Wind on the surface material (grass and wind plan PR 3): how hard and
//! which way it blows, and the creatures grass parts round, read by grass's
//! vertex stage (`grass.wesl`) and trees' (`tree_sway.wesl`) through
//! `wind.wesl`. Only trees' swaying copies take the trees' stage
//! (`SightMaskKey`); every other surface ignores it.

use std::sync::OnceLock;

use bevy::prelude::*;
use bevy::render::render_resource::ShaderType;
use bevy::shader::Shader;

use super::SightMask;

/// The most creatures grass parts round at once.
/// (`SwayParams::parting` writes it out as 16 for the WebGL 2 check.)
pub const MOST_PARTING: usize = 16;

/// Order matches `struct Sway` in `wind.wesl`: 288 bytes, a multiple of 16
/// as WebGL 2 needs.
#[derive(ShaderType, Reflect, Clone, Copy, Debug, Default, PartialEq)]
pub(in crate::dungeon_map::sight_lines) struct SwayParams {
    /// The way it blows (world `x` and `z`, of length 1), how hard for
    /// grass (0 still to 1 a storm) and how far trees lean (0 still to 1
    /// their most).
    pub(super) wind: Vec4,
    /// `x` 1 for trees' vertex stage; `y` how many of `parting` are used.
    pub(super) shape: Vec4,
    /// Creatures standing in grass: world `x`, `z`, the radius of their
    /// base, and `w` unused.
    pub(super) parting: [Vec4; 16],
}

/// The wind as the shaders take it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wind {
    /// Which way it blows, world `x` and `z`, of length 1.
    pub towards: Vec2,
    /// How hard grass sways: 0 still to 1 a storm.
    pub grass: f32,
    /// How far trees lean: 0 still to 1 their most.
    pub trees: f32,
}

/// Trees' vertex stage, loaded once (`load_tree_vertex`).
static TREE_VERTEX: OnceLock<Handle<Shader>> = OnceLock::new();

/// Loads trees' vertex stage, before any swaying tree is drawn.
pub fn load_tree_vertex(asset_server: &AssetServer) {
    TREE_VERTEX.get_or_init(|| asset_server.load("shaders/tree_sway.wesl"));
}

/// Trees' vertex stage, once loaded.
pub(super) fn tree_vertex() -> Option<Handle<Shader>> {
    TREE_VERTEX.get().cloned()
}

impl SightMask {
    /// Draws the surface as a tree leaning in the wind (by each vertex's
    /// height in its model).
    pub fn set_tree_sway(&mut self) {
        self.sway.shape.x = 1.0;
    }

    /// Whether the surface sways as a tree.
    pub(super) fn tree_sways(&self) -> bool {
        self.sway.shape.x > 0.5
    }

    /// The wind it is drawn in.
    pub fn wind(&self) -> Wind {
        let wind = self.sway.wind;
        Wind {
            towards: wind.truncate().truncate(),
            grass: wind.z,
            trees: wind.w,
        }
    }

    pub fn set_wind(&mut self, wind: Wind) {
        self.sway.wind = wind.towards.extend(wind.grass).extend(wind.trees);
    }

    /// The creatures grass parts round, as drawn now.
    pub fn parting(&self) -> &[Vec4] {
        &self.sway.parting[..self.sway.shape.y as usize]
    }

    /// Parts grass round these creatures (world `x`, `z`, radius), the first
    /// `MOST_PARTING` of them.
    pub fn set_parting(&mut self, creatures: &[Vec4]) {
        let count = creatures.len().min(MOST_PARTING);
        self.sway.parting = [Vec4::ZERO; MOST_PARTING];
        self.sway.parting[..count].copy_from_slice(&creatures[..count]);
        self.sway.shape.y = count as f32;
    }
}
