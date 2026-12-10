//! The kinds of surface, each with its own tile picture.

use shared::dungeon::Cell;

/// The kinds of surface, each drawn with its own tile picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    Floor,
    Wall,
    /// Door leaves.
    Door,
    /// Door and window frames, stair rails, ladders and ropes' pegs.
    Timber,
    Ground,
    Water,
    Lava,
    /// The wall's picture fading out across the floor beside a natural wall.
    WallBlend,
    /// A town's roads, gardens, buildings and hedges, from one picture.
    Town,
    /// The same picture fading out by each corner's opacity: a mill's sail.
    TownBlend,
    /// Tables, chairs and benches: wood grain and stone, tinted per vertex.
    Furniture,
}

impl Surface {
    pub const ALL: [Self; 11] = [
        Self::Floor,
        Self::Wall,
        Self::Door,
        Self::Timber,
        Self::Ground,
        Self::Water,
        Self::Lava,
        Self::WallBlend,
        Self::Town,
        Self::TownBlend,
        Self::Furniture,
    ];

    /// The surface the floor of a cell is drawn with.
    pub fn of_flat(cell: Cell) -> Self {
        match cell {
            Cell::Ground
            | Cell::CoveredGround
            | Cell::Field
            | Cell::Fence
            | Cell::FieldGate
            | Cell::HerbBed
            | Cell::Grass
            | Cell::Garden
            | Cell::Tree => Self::Ground,
            Cell::Water | Cell::Shallows => Self::Water,
            Cell::Lava => Self::Lava,
            _ => Self::Floor,
        }
    }
}
