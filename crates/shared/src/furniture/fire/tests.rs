use super::*;
use crate::crafting_bench::Craft;
use crate::door::Side;
use crate::fireplace::Fireplace;
use crate::furniture::{Material, Stone};

fn piece(furniture: Furniture, length: u8) -> Piece {
    Piece {
        at: (4, 7),
        size: (length, 1),
        facing: Side::South,
        material: Material::Stone(Stone::Granite),
        furniture,
    }
}

fn fires(piece: &Piece) -> Vec<(i64, i64)> {
    piece.fire_cells().collect()
}

#[test]
fn fired_benches_burn_all_over_and_others_not_at_all() {
    for craft in Craft::ALL {
        let bench = piece(Furniture::CraftingBench { craft }, craft.length());
        let expected = match craft.is_fired() {
            true => bench.cells().collect(),
            false => Vec::new(),
        };
        assert_eq!(fires(&bench), expected, "{craft:?}");
        assert_eq!(bench.has_fire(), craft.is_fired(), "{craft:?}");
    }
}

#[test]
fn a_fireplace_burns_only_where_its_fire_is() {
    let of = |length| {
        let fireplace = Fireplace { length };
        fires(&piece(Furniture::Fireplace { fireplace }, length))
    };
    assert_eq!(of(1), [(4, 7)]);
    assert_eq!(of(2), [(4, 7)], "not the log basket");
    assert_eq!(of(3), [(5, 7)], "not the settles");
}
