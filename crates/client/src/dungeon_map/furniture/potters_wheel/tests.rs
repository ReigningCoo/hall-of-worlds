use bevy::prelude::*;
use shared::crafting_bench::{Craft, POTTERS_WHEEL_TOOLS};
use shared::door::Side;
use shared::furniture::{Furniture, Material, Piece, Wood};
use shared::item::ItemKind;

use super::super::frame::Frame;
use super::{BOARD_TOP, HEAD_TOP, parts, tool_place};
use crate::dungeon_map::CELL_SIZE;

fn wheel(facing: Side) -> Piece {
    Piece {
        at: (2, 3),
        size: (1, 1),
        facing,
        material: Material::Wood(Wood::Ash),
        furniture: Furniture::CraftingBench {
            craft: Craft::PottersWheel,
        },
    }
}

const SIDES: [Side; 4] = [Side::North, Side::East, Side::South, Side::West];

/// Inside its frame's box, any way round.
fn inside(piece: &Piece, point: Vec3) -> bool {
    let (length, width) = Frame::of(piece).size(piece);
    (0.0..=length).contains(&point.x) && (0.0..=width).contains(&point.z)
}

/// Every way round it stays in its cell, its wheel head under the pot.
#[test]
fn a_potters_wheel_stays_in_its_cell() {
    for facing in SIDES {
        let piece = wheel(facing);
        let parts = parts(&piece);
        for part in &parts {
            for point in [part.low, part.high] {
                assert!(inside(&piece, point), "{facing:?}: {point}");
            }
        }
        assert!(parts.iter().any(|part| part.high.y == HEAD_TOP));
        assert!(parts.iter().any(|part| part.low.y == HEAD_TOP));
    }
}

/// Its three tools lie on its boards, in its cell and apart.
#[test]
fn each_pottery_tool_has_its_own_place() {
    for facing in SIDES {
        let piece = wheel(facing);
        let places: Vec<Vec3> = POTTERS_WHEEL_TOOLS
            .iter()
            .map(|&kind| tool_place(&piece, kind).expect("a place").0)
            .collect();
        for (i, a) in places.iter().enumerate() {
            assert!(inside(&piece, *a), "{facing:?}: {a}");
            assert_eq!(a.y, BOARD_TOP);
            for b in &places[i + 1..] {
                let apart = Vec2::new(a.x - b.x, a.z - b.z).length();
                assert!(apart > CELL_SIZE * 0.2, "{a} {b}");
            }
        }
        assert!(tool_place(&piece, ItemKind::GlassPot).is_none());
    }
}
