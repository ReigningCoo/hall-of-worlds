use bevy::prelude::*;
use shared::door::Side;
use shared::dungeon::{Level, Sight};
use shared::furniture::{ChairStyle, Furniture, Material, Piece, Wood};

use super::furniture_patches;
use crate::common::{CurrentDungeon, DrawnGround};
use crate::dungeon_map::Shown;

fn room_with_chair() -> CurrentDungeon {
    let mut level = Level::test_room();
    let style = ChairStyle::ALL[0];
    level.place_furniture(Piece {
        at: (3, 1),
        size: (1, 1),
        facing: Side::South,
        material: Material::Wood(Wood::Ash),
        furniture: Furniture::Chair { style, arms: false },
    });
    CurrentDungeon { level, ..default() }
}

/// Only the chair's cell in sight.
fn one_cell(level: &Level) -> Sight {
    let mut sight = Sight::new(level);
    sight.insert(3, 1);
    sight
}

/// A chair in sight has patches, all on its cell; one remembered but out of
/// sight has none.
#[test]
fn only_under_what_is_in_sight() {
    let dungeon = room_with_chair();
    let ground = DrawnGround::default();
    let mut shown = Shown::default();
    assert!(furniture_patches(&dungeon, &shown, &ground).is_empty());
    shown.sight = Some(Sight::new(&dungeon.level));
    assert!(furniture_patches(&dungeon, &shown, &ground).is_empty());
    shown.sight = Some(one_cell(&dungeon.level));
    let patches = furniture_patches(&dungeon, &shown, &ground);
    assert!(patches.len() > 1, "the whole and its legs");
    for patch in patches {
        let off = (patch.middle - Vec2::new(3.0, 1.0)).abs();
        assert!(off.max_element() < 0.6, "{patch:?}");
    }
}
