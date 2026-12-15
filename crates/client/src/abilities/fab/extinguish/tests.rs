use shared::door::Side;
use shared::dungeon::{Cell, Level};
use shared::fireplace::{Fireplace, Fireside};
use shared::furniture::{Furniture, Material, Piece, Stone, footprint};

use super::*;
use crate::common::FabThing;

fn fire_target(part: FabPart) -> FabTarget {
    let mut target = FabTarget::new(FabThing::Ground, "Campfire", Vec2::ZERO);
    target.categories.add(FabCategory::Fire);
    target.cell = Some((0, 0));
    target.part = part;
    target
}

fn fireplace() -> Piece {
    let furniture = Furniture::Fireplace {
        fireplace: Fireplace { length: 1 },
    };
    Piece {
        at: (0, 0),
        size: footprint(furniture, (1, 1), Side::South),
        facing: Side::South,
        material: Material::Stone(Stone::Granite),
        furniture,
    }
}

#[test]
fn only_a_fire_burning_kindling_is_offered() {
    let mut level = Level::new(0, 0, 2, 1);
    level.set(0, 0, Cell::Ground);
    let mut benches = Benches::default();
    let campfire = fire_target(FabPart::None);
    assert!(!burning(&campfire, &level, &benches), "burnt out");
    level.set_campfire(0, 0, Some(3));
    assert!(burning(&campfire, &level, &benches));
    let piece = fireplace();
    let hearth = fire_target(FabPart::Piece(piece));
    assert!(!burning(&hearth, &level, &benches), "unlit");
    benches.1.insert(piece.at);
    assert!(burning(&hearth, &level, &benches));
    let mut side = Fireside::new(Fireplace { length: 1 });
    side.always_lit = true;
    benches.0.insert(piece.at, Held::Fire(side));
    assert!(!burning(&hearth, &level, &benches), "lit for good");
}
