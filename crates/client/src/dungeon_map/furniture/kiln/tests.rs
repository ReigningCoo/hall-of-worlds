use bevy::prelude::*;
use shared::crafting_bench::Craft;
use shared::door::Side;
use shared::furniture::{Furniture, Material, Piece, Stone};

use super::super::frame::Frame;
use super::{MOUTH_TOP, TOP, fire_place, parts};
use crate::dungeon_map::CELL_SIZE;

fn kiln(facing: Side) -> Piece {
    let size = match facing {
        Side::North | Side::South => (2, 1),
        Side::East | Side::West => (1, 2),
    };
    Piece {
        at: (2, 3),
        size,
        facing,
        material: Material::Stone(Stone::Limestone),
        furniture: Furniture::CraftingBench { craft: Craft::Kiln },
    }
}

/// Every way round it stays in its cells, as tall as its chimney, its fire
/// in the mouth at the front of the first cell, under the lintel.
#[test]
fn a_kiln_stays_in_its_cells_with_its_fire_in_the_mouth() {
    for facing in [Side::North, Side::East, Side::South, Side::West] {
        let piece = kiln(facing);
        let (length, width) = Frame::of(&piece).size(&piece);
        let inside =
            |point: Vec3| (0.0..=length).contains(&point.x) && (0.0..=width).contains(&point.z);
        let parts = parts(&piece);
        for part in &parts {
            for point in [part.low, part.high] {
                assert!(inside(point), "{facing:?}: {point}");
            }
        }
        let highest = parts
            .iter()
            .fold(0.0f32, |most, part| most.max(part.high.y));
        assert_eq!(highest, TOP);
        let fire = fire_place(&piece);
        assert!(inside(fire), "{facing:?}: {fire}");
        assert!(
            fire.y < MOUTH_TOP && fire.z < CELL_SIZE,
            "{facing:?}: {fire}"
        );
        // Well off the middle of its depth: at the front.
        assert!(
            (fire.x - length / 2.0).abs() > CELL_SIZE * 0.3,
            "{facing:?}: {fire}"
        );
        // The opening and the pots are their own stone.
        assert!(parts.iter().any(|part| part.material.is_some()));
    }
}
