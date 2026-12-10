//! What a town's surfaces are drawn with: a tile of the atlas (windows,
//! doors, hedges, fences, gardens and fields), or a made surface's texture
//! (roads, walls, roofs, walls round sites), each its own `Surface`.

use super::super::mesh::{Built, Surface};
use super::atlas_uv;

/// A tile of the town atlas, or a made surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::dungeon_map) enum Paint {
    Tile(usize),
    Built(Built),
}

/// The surface a face goes on, with its picture coordinates.
pub(in crate::dungeon_map) struct Painted {
    pub(in crate::dungeon_map) surface: Surface,
    pub(in crate::dungeon_map) uvs: [[f32; 2]; 4],
}

impl Paint {
    pub(in crate::dungeon_map) fn surface(self) -> Surface {
        match self {
            Self::Tile(_) => Surface::Town,
            Self::Built(built) => Surface::Built(built),
        }
    }

    /// Picture coordinates for a point given across and down a tile (0 to 1).
    /// A texture takes its own from where the face is (`dress`), so these
    /// only matter for a tile.
    pub(in crate::dungeon_map) fn uv(self, u: f32, v: f32) -> [f32; 2] {
        match self {
            Self::Tile(tile) => atlas_uv(tile, u, v),
            Self::Built(_) => [u, v],
        }
    }

    /// A face's four corners, given across and down a tile.
    pub(in crate::dungeon_map) fn corners(self, at: [(f32, f32); 4]) -> Painted {
        Painted {
            surface: self.surface(),
            uvs: at.map(|(u, v)| self.uv(u, v)),
        }
    }
}

/// Coordinates in the atlas are on the town's own surface.
impl From<[[f32; 2]; 4]> for Painted {
    fn from(uvs: [[f32; 2]; 4]) -> Self {
        Self {
            surface: Surface::Town,
            uvs,
        }
    }
}
