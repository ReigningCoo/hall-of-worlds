//! The small rooms off the lower floor's hall, 5 × 3 with their door in the
//! middle of the north wall: that column is left clear.

use super::super::super::RoomKind;
use super::super::{OAK, PINE, piece};
use crate::chest::{Chest, Wardrobe};
use crate::door::Side;
use crate::furnishings::against_wall;
use crate::furniture::{Barrel, Bed, BenchStyle, Crates, Furniture, Piece, Sacks, TableStyle};

/// The pieces of a room of `kind` whose north-west cell is `(x, y)`; none for
/// any other kind.
pub(super) fn pieces(kind: RoomKind, (x, y): (i64, i64)) -> Vec<Piece> {
    let single = |furniture, dx, dy| piece(furniture, (x + dx, y + dy), (1, 1), Side::South, PINE);
    let to_south =
        |furniture, dx, dy, size| against_wall(furniture, (x + dx, y + dy), size, Side::South, OAK);
    match kind {
        // Two beds with their heads to the far wall, a chest beside each.
        RoomKind::Bunkroom => {
            let bed = Furniture::Bed { bed: Bed::Single };
            let chest = Furniture::Chest {
                chest: Chest::Small,
            };
            vec![
                to_south(bed, 0, 1, (2, 1)),
                to_south(chest, 1, 2, (1, 1)),
                to_south(chest, 3, 2, (1, 1)),
                to_south(bed, 4, 1, (2, 1)),
            ]
        }
        RoomKind::Store => {
            let crates = |crates| Furniture::Crates { crates };
            let sacks = |sacks| Furniture::Sacks { sacks };
            let barrel = Furniture::Barrel {
                barrel: Barrel::Bare,
            };
            vec![
                single(crates(Crates::Three), 0, 0),
                single(crates(Crates::Four), 0, 2),
                single(crates(Crates::Two), 1, 2),
                single(barrel, 4, 0),
                single(sacks(Sacks::Heap), 4, 2),
                single(sacks(Sacks::One), 3, 2),
            ]
        }
        // Barrels of water, a table for the basins and a bench.
        RoomKind::WashRoom => {
            let barrel = Furniture::Barrel {
                barrel: Barrel::Bare,
            };
            let table = Furniture::Table {
                style: TableStyle::Trestle,
            };
            let bench = Furniture::Bench {
                style: BenchStyle::LongStool,
            };
            vec![
                single(barrel, 0, 2),
                piece(table, (x + 1, y + 2), (3, 1), Side::East, PINE),
                single(barrel, 4, 2),
                piece(bench, (x + 3, y), (2, 1), Side::South, PINE),
            ]
        }
        RoomKind::Linen => {
            let wardrobe = Furniture::Wardrobe {
                wardrobe: Wardrobe::Wide,
            };
            let chest = Furniture::Chest {
                chest: Chest::Large,
            };
            let at = |dx| (x + dx, y);
            vec![
                to_south(wardrobe, 0, 2, (2, 1)),
                to_south(wardrobe, 3, 2, (2, 1)),
                against_wall(chest, at(0), (2, 1), Side::West, OAK),
                against_wall(chest, at(4), (2, 1), Side::East, OAK),
            ]
        }
        _ => Vec::new(),
    }
}
