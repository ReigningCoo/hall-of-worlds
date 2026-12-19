//! What a town's roads, buildings and the walls round sites are made of, each
//! drawn with its own texture (`theme::built_texture`), so each its own
//! `Surface`.

use shared::dungeon::Cell;
use shared::site::{RoofKind, WallKind, WallMaterial};

/// A made surface of a town's (or of a wall round a site).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Built {
    // Roads, poorest first.
    DirtTrack,
    GravelTrack,
    Boards,
    Cobblestone,
    Flagstones,
    DressedStone,
    // Buildings' walls.
    Wattle,
    Timber,
    Plaster,
    Brick,
    Stone,
    // Roofs.
    MudAndSticks,
    Thatch,
    Shingles,
    ClayTiles,
    Slates,
    // Walls round sites.
    Palisade,
    PlankWall,
    RoughStone,
    StoneBlocks,
}

impl Built {
    pub const ALL: [Self; 20] = [
        Self::DirtTrack,
        Self::GravelTrack,
        Self::Boards,
        Self::Cobblestone,
        Self::Flagstones,
        Self::DressedStone,
        Self::Wattle,
        Self::Timber,
        Self::Plaster,
        Self::Brick,
        Self::Stone,
        Self::MudAndSticks,
        Self::Thatch,
        Self::Shingles,
        Self::ClayTiles,
        Self::Slates,
        Self::Palisade,
        Self::PlankWall,
        Self::RoughStone,
        Self::StoneBlocks,
    ];

    /// Whether it is a roof's surface.
    pub fn is_roof(self) -> bool {
        matches!(
            self,
            Self::MudAndSticks | Self::Thatch | Self::Shingles | Self::ClayTiles | Self::Slates
        )
    }

    /// Whether it is a wall's surface: a building's or round a site.
    pub fn is_wall(self) -> bool {
        matches!(
            self,
            Self::Wattle
                | Self::Timber
                | Self::Plaster
                | Self::Brick
                | Self::Stone
                | Self::Palisade
                | Self::PlankWall
                | Self::RoughStone
                | Self::StoneBlocks
        )
    }

    /// A road's surface (a bridge is boards), or `None` for any other cell.
    pub fn of_road(cell: Cell) -> Option<Self> {
        Some(match cell {
            Cell::DirtTrack => Self::DirtTrack,
            Cell::GravelTrack => Self::GravelTrack,
            Cell::WoodenBoards | Cell::Bridge => Self::Boards,
            Cell::Cobblestone => Self::Cobblestone,
            Cell::Flagstones => Self::Flagstones,
            Cell::DressedStone => Self::DressedStone,
            _ => return None,
        })
    }

    pub fn of_walls(kind: WallKind) -> Self {
        match kind {
            WallKind::Wattle => Self::Wattle,
            WallKind::Timber => Self::Timber,
            WallKind::Plaster => Self::Plaster,
            WallKind::Brick => Self::Brick,
            WallKind::Stone => Self::Stone,
        }
    }

    pub fn of_roof(kind: RoofKind) -> Self {
        match kind {
            RoofKind::MudAndSticks => Self::MudAndSticks,
            RoofKind::Thatch => Self::Thatch,
            RoofKind::WoodenShingles => Self::Shingles,
            RoofKind::ClayTiles => Self::ClayTiles,
            RoofKind::SlateTiles => Self::Slates,
        }
    }

    pub fn of_rampart(material: WallMaterial) -> Self {
        match material {
            WallMaterial::Log => Self::Palisade,
            WallMaterial::Plank => Self::PlankWall,
            WallMaterial::Stone => Self::RoughStone,
            WallMaterial::Block => Self::StoneBlocks,
        }
    }
}
