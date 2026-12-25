use shared::door::Side;
use shared::furniture::{Furniture, TableStyle, Wood};

use super::super::super::cell_of;
use super::*;
use crate::common::DrawOrigin;

/// Far across the planet, each cell of a long piece draws the leaning parts
/// over it.
#[test]
fn leaning_parts_are_drawn_by_their_own_cell_in_the_wilderness() {
    let origin = DrawOrigin {
        x: 99_990,
        y: 50_010,
    };
    let piece = Piece {
        at: (100_000, 50_000),
        size: (3, 1),
        facing: Side::East,
        material: Material::Wood(Wood::Oak),
        furniture: Furniture::Table {
            style: TableStyle::Trestle,
        },
    };
    let frame = Frame::of(&piece, origin);
    let cell = |along: f32| {
        let middle = frame.place(Vec3::new(along, 0.0, 0.5) * CELL_SIZE);
        cell_drawing(&piece, cell_of(origin, middle))
    };
    assert_eq!(cell(0.4), (100_000, 50_000));
    assert_eq!(cell(1.5), (100_001, 50_000));
    assert_eq!(cell(2.6), (100_002, 50_000));
    // Leaning out past its end: the last cell.
    assert_eq!(cell(3.2), (100_002, 50_000));
}
