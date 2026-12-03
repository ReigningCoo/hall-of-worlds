use bevy::prelude::*;
use shared::crafting_bench::{Craft, FORGE_TOOLS};
use shared::door::Side;
use shared::furniture::{Furniture, Material, Piece, Stone};
use shared::item::ItemKind;

use super::super::frame::Frame;
use super::{BED, STUMP_TOP, fire_place, parts, tool_place};

fn forge(facing: Side) -> Piece {
    let size = match facing {
        Side::North | Side::South => (2, 1),
        Side::East | Side::West => (1, 2),
    };
    Piece {
        at: (2, 3),
        size,
        facing,
        material: Material::Stone(Stone::Granite),
        furniture: Furniture::CraftingBench {
            craft: Craft::Forge,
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
fn a_forge_stays_in_its_cells_with_its_wood_and_coals_their_own() {
    for facing in SIDES {
        let piece = forge(facing);
        let parts = parts(&piece);
        for part in &parts {
            for point in [part.low, part.high] {
                assert!(inside(&piece, point), "{facing:?}: {point}");
            }
        }
        assert!(parts.iter().any(|part| part.material.is_some()));
        assert!(parts.iter().any(|part| part.material.is_none()));
        // The fire burns on the bed, inside the Forge.
        let fire = fire_place(&piece);
        assert_eq!(fire.y, BED);
        assert!(inside(&piece, fire), "{facing:?}: {fire}");
    }
}

#[test]
fn each_forge_tool_has_its_own_place_apart_from_the_others() {
    for facing in SIDES {
        let piece = forge(facing);
        let places: Vec<Vec3> = FORGE_TOOLS
            .iter()
            .map(|&kind| tool_place(&piece, kind).expect("a place").0)
            .collect();
        for (i, a) in places.iter().enumerate() {
            assert!(inside(&piece, *a), "{facing:?}: {a}");
            for b in &places[i + 1..] {
                let apart = Vec2::new(a.x - b.x, a.z - b.z).length();
                assert!(apart > crate::dungeon_map::CELL_SIZE * 0.3, "{a} {b}");
            }
        }
        let anvil = tool_place(&piece, ItemKind::Anvil).unwrap().0;
        assert_eq!(anvil.y, STUMP_TOP);
        assert!(tool_place(&piece, ItemKind::Cauldron).is_none());
    }
}
