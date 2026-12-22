use shared::door::Side;
use shared::dungeon::Level;
use shared::furniture::{Barrel, Furniture, Material, Piece, TableStyle, Wood};

use super::floor_boxes;
use crate::common::DrawOrigin;
use crate::dungeon_map::CELL_SIZE;

fn piece(furniture: Furniture, size: (u8, u8), facing: Side) -> Piece {
    Piece {
        at: (2, 3),
        size,
        facing,
        material: Material::Wood(Wood::Ash),
        furniture,
    }
}

/// Every wooden table stands on something, its feet under its own top and its
/// top over its own cells, whichever way it runs.
#[test]
fn tables_stand_on_their_cells() {
    let level = Level::new(0, 0, 8, 8);
    for style in TableStyle::ALL {
        for (size, facing) in [((3, 1), Side::East), ((1, 3), Side::South)] {
            let table = piece(Furniture::Table { style }, size, facing);
            let (whole, feet) = floor_boxes(&level, &table, DrawOrigin::default()).unwrap();
            assert!(!feet.is_empty(), "{style:?}");
            for foot in feet {
                let past = (whole.min - foot.min).max(foot.max - whole.max);
                assert!(past.max_element() < 1e-3, "{style:?}");
            }
            let low = (bevy::math::Vec2::new(2.0, 3.0) - 0.5) * CELL_SIZE;
            let high = low + bevy::math::Vec2::new(size.0.into(), size.1.into()) * CELL_SIZE;
            assert!(whole.min.cmpge(low - 0.5).all(), "{style:?} {whole:?}");
            assert!(whole.max.cmple(high + 0.5).all(), "{style:?} {whole:?}");
        }
    }
}

/// A barrel is drawn with decor, which brings its own patch.
#[test]
fn decor_has_none() {
    let level = Level::new(0, 0, 8, 8);
    let barrel = piece(
        Furniture::Barrel {
            barrel: Barrel::ALL[0],
        },
        (1, 1),
        Side::South,
    );
    assert!(floor_boxes(&level, &barrel, DrawOrigin::default()).is_none());
}
