use bevy::prelude::*;
use shared::crafting_bench::{Craft, GLASS_FURNACE_TOOLS};
use shared::door::Side;
use shared::furniture::{Furniture, Material, Piece, Stone};
use shared::item::ItemKind;

use super::super::frame::Frame;
use super::{LEDGE, LEHR_TOP, MARVER_TOP, fire_place, parts, tool_place};
use crate::dungeon_map::CELL_SIZE;

fn furnace(facing: Side) -> Piece {
    let size = match facing {
        Side::North | Side::South => (3, 1),
        Side::East | Side::West => (1, 3),
    };
    Piece {
        at: (2, 3),
        size,
        facing,
        material: Material::Stone(Stone::Granite),
        furniture: Furniture::CraftingBench {
            craft: Craft::GlassFurnace,
        },
    }
}

const SIDES: [Side; 4] = [Side::North, Side::East, Side::South, Side::West];

/// Inside its frame's box, any way round.
fn inside(piece: &Piece, point: Vec3) -> bool {
    let (length, width) = Frame::of(piece).size(piece);
    (0.0..=length).contains(&point.x) && (0.0..=width).contains(&point.z)
}

#[test]
fn a_glass_furnace_stays_in_its_cells_with_its_fire_at_the_glory_hole() {
    for facing in SIDES {
        let piece = furnace(facing);
        let parts = parts(&piece);
        for part in &parts {
            for point in [part.low, part.high] {
                assert!(inside(&piece, point), "{facing:?}: {point}");
            }
        }
        assert!(parts.iter().any(|part| part.material.is_some()));
        // The fire burns on the ledge, in the first cell, nearer the front
        // than the furnace's middle.
        let fire = fire_place(&piece);
        assert_eq!(fire.y, LEDGE);
        assert!(inside(&piece, fire), "{facing:?}: {fire}");
        assert!(fire.z < CELL_SIZE, "{facing:?}: {fire}");
    }
}

#[test]
fn each_glass_tool_has_its_own_place_apart_from_the_others() {
    for facing in SIDES {
        let piece = furnace(facing);
        let places: Vec<Vec3> = GLASS_FURNACE_TOOLS
            .iter()
            .map(|&kind| tool_place(&piece, kind).expect("a place").0)
            .collect();
        for (i, a) in places.iter().enumerate() {
            assert!(inside(&piece, *a), "{facing:?}: {a}");
            for b in &places[i + 1..] {
                let apart = Vec2::new(a.x - b.x, a.z - b.z).length();
                assert!(apart > CELL_SIZE * 0.3, "{a} {b}");
            }
        }
        let jacks = tool_place(&piece, ItemKind::Jacks).unwrap().0;
        assert_eq!(jacks.y, MARVER_TOP);
        let iron = tool_place(&piece, ItemKind::BlowingIron).unwrap().0;
        assert_eq!(iron.y, LEHR_TOP);
        assert!(tool_place(&piece, ItemKind::Anvil).is_none());
    }
}
