use crate::bottle_rack::{BottleRack, BottleRackKind};
use crate::decor::{Decor, Rug, RugColour, RugPattern};
use crate::door::Swing;
use crate::dungeon::{Cell, Level, RoomId};
use crate::fruit::FruitPlant;
use crate::fungus::FungusPatch;
use crate::furniture::{Furniture, Piece, Side, TableStyle};
use crate::herb::HerbPatch;
use crate::material::{Material, Wood};
use crate::tree::{TreeKind, TreeStage};
use crate::vegetable::VegetablePlant;

const AT: (i64, i64) = (6, 6);

fn piece(at: (i64, i64), size: (u8, u8), furniture: Furniture) -> Piece {
    Piece {
        at,
        size,
        facing: Side::South,
        material: Material::Wood(Wood::Oak),
        furniture,
    }
}

/// A level with one of everything at or from `AT`, and what lies over the
/// whole of it.
fn with_everything() -> Level {
    let (x, y) = AT;
    let mut level = Level::new(0, 0, 12, 12);
    level.set(x, y, Cell::Door);
    level.set_room(x, y, Some(RoomId(3)));
    level.set_swing(x, y, Swing::Closed);
    level.set_locked(x, y, true);
    let style = TableStyle::Trestle;
    level.place_furniture(piece(AT, (2, 1), Furniture::Table { style }));
    let rack = BottleRack {
        kind: BottleRackKind::Spirit,
        length: 2,
    };
    level.place_furniture(piece(AT, (2, 1), Furniture::BottleRack { rack }));
    level.place_decor(Decor::Rug {
        at: AT,
        size: (2, 2),
        rug: Rug {
            pattern: RugPattern::Striped,
            colour: RugColour::Madder,
        },
    });
    let (phase, picked) = (7, Some(9));
    let herb = "a".to_owned();
    level.set_herb(
        x,
        y,
        HerbPatch {
            herb,
            phase,
            picked,
        },
    );
    let fruit = "b".to_owned();
    level.set_fruit(
        x,
        y,
        FruitPlant {
            fruit,
            phase,
            picked,
        },
    );
    let vegetable = "c".to_owned();
    level.set_vegetable(
        x,
        y,
        VegetablePlant {
            vegetable,
            phase,
            picked,
        },
    );
    let fungus = "d".to_owned();
    level.set_fungus(
        x,
        y,
        FungusPatch {
            fungus,
            phase,
            picked,
        },
    );
    level.set_felled(x, y, Some(TreeStage::Stump));
    level.set_tree_kind(x, y, Some(TreeKind::ALL[0]));
    level.set_campfire(x, y, Some(4));
    level.set_spell_fog(x, y, 200);
    level.set_outdoor_fog(30);
    level.set_snow_lies(true);
    level.set_natural_walls(true);
    level
}

#[test]
fn everything_stays_where_the_two_overlap() {
    let level = with_everything();
    let moved = level.moved_to((4, 4, 12, 12));
    assert_eq!(moved.bounds(), (4, 4, 12, 12));
    // Back over the first bounds it is the same level: nothing was lost.
    assert_eq!(moved.moved_to((0, 0, 12, 12)), level);
}

#[test]
fn what_is_left_outside_is_dropped() {
    let moved = with_everything().moved_to((8, 0, 12, 12));
    // The rest is over the whole level, not on its cells.
    let mut empty = Level::new(8, 0, 12, 12);
    empty.set_outdoor_fog(30);
    empty.set_snow_lies(true);
    empty.set_natural_walls(true);
    assert_eq!(moved, empty);
}

#[test]
fn a_piece_with_a_cell_inside_stays_whole() {
    let moved = with_everything().moved_to((7, 0, 12, 12));
    assert_eq!(moved.furniture_at(7, 6).unwrap().at, AT);
    assert_eq!(moved.furniture_on_top_at(7, 6).unwrap().at, AT);
    assert_eq!(moved.decor().count(), 1);
    assert!(
        moved.herb(6, 6).is_none(),
        "what lies on one cell goes with it"
    );
}
