//! The kinds of surface, each with its own tile picture.

use shared::dungeon::Cell;

use super::Built;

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
    /// Murky water: deep, its bed hidden.
    MurkyWater,
    /// Wet mud, drawn as a slow, thick liquid at shallows' depth.
    Mud,
    /// Water frozen by a spell.
    Ice,
    /// The wall's picture fading out across the floor beside a natural wall.
    WallBlend,
    /// A town's gardens, hedges, windows, doors and fences, from one picture
    /// (`town_atlas.png`), and the black middle of roofs.
    Town,
    /// The same picture fading out by each corner's opacity: a mill's sail.
    TownBlend,
    /// Tables, chairs and benches: wood grain and stone, tinted per vertex.
    Furniture,
    /// A town's roads, buildings' walls and roofs, and walls round sites: a
    /// texture each.
    Built(Built),
}

/// The surfaces with no texture of their own to choose.
const PLAIN: [Surface; 14] = [
    Surface::Floor,
    Surface::Wall,
    Surface::Door,
    Surface::Timber,
    Surface::Ground,
    Surface::Water,
    Surface::Lava,
    Surface::WallBlend,
    Surface::Town,
    Surface::TownBlend,
    Surface::Furniture,
    Surface::MurkyWater,
    Surface::Mud,
    Surface::Ice,
];

impl Surface {
    /// Every surface, in the order of `index`: the meshes and materials are
    /// kept in this order.
    pub const ALL: [Self; PLAIN.len() + Built::ALL.len()] = {
        let mut all = [Self::Floor; PLAIN.len() + Built::ALL.len()];
        let mut i = 0;
        while i < all.len() {
            all[i] = if i < PLAIN.len() {
                PLAIN[i]
            } else {
                Self::Built(Built::ALL[i - PLAIN.len()])
            };
            i += 1;
        }
        all
    };

    /// Where the surface is in `ALL`.
    pub const fn index(self) -> usize {
        match self {
            Self::Floor => 0,
            Self::Wall => 1,
            Self::Door => 2,
            Self::Timber => 3,
            Self::Ground => 4,
            Self::Water => 5,
            Self::Lava => 6,
            Self::WallBlend => 7,
            Self::Town => 8,
            Self::TownBlend => 9,
            Self::Furniture => 10,
            Self::MurkyWater => 11,
            Self::Mud => 12,
            Self::Ice => 13,
            Self::Built(built) => PLAIN.len() + built as usize,
        }
    }

    /// A surface of a town's (or a site's walls), always drawn solid, even
    /// remembered: a whole town is remembered at once, and blended meshes
    /// wouldn't sort.
    pub fn is_town(self) -> bool {
        matches!(self, Self::Town | Self::Built(_))
    }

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
            Cell::MurkyWater => Self::MurkyWater,
            Cell::Mud => Self::Mud,
            Cell::Ice => Self::Ice,
            _ => Self::Floor,
        }
    }
}

#[cfg(test)]
mod tests;
