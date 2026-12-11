use crate::common::DrawOrigin;
use bevy::prelude::*;
use shared::crafting_bench::{Craft, TAILOR_TABLE_TOOLS};
use shared::door::Side;
use shared::furniture::{Furniture, Material, Piece, Wood};

use super::super::frame::Frame;
use super::{BOLT_TOP, parts, tool_spot};
use crate::dungeon_map::CELL_SIZE;

fn bench(facing: Side) -> Piece {
    let long = Craft::TailorTable.length();
    let size = match facing {
        Side::North | Side::South => (long, 1),
        Side::East | Side::West => (1, long),
    };
    Piece {
        at: (2, 3),
        size,
        facing,
        material: Material::Wood(Wood::Oak),
        furniture: Furniture::CraftingBench {
            craft: Craft::TailorTable,
        },
    }
}

const SIDES: [Side; 4] = [Side::North, Side::East, Side::South, Side::West];

/// Where a part's middle lies from the bench's middle towards its front.
fn ahead(piece: &Piece, at: Vec3) -> f32 {
    let frame = Frame::of(piece, DrawOrigin::default());
    let (length, width) = frame.size(piece);
    let middle = frame.place(Vec3::new(length, 0.0, width) / 2.0);
    let (dx, dy) = piece.facing.beside((0, 0));
    (at - middle).dot(Vec3::new(dx as f32, 0.0, dy as f32))
}

/// Every way round it stays in its cells, tops of leaning parts too.
fn stays_in_its_cells(piece: &Piece, parts: &[super::Part]) {
    let frame = Frame::of(piece, DrawOrigin::default());
    let (length, width) = frame.size(piece);
    for part in parts {
        let lean = Vec3::new(part.lean.x, 0.0, part.lean.y);
        for point in [part.low, part.high, part.low + lean, part.high + lean] {
            assert!(
                (-0.001..=length + 0.001).contains(&point.x)
                    && (-0.001..=width + 0.001).contains(&point.z),
                "{:?}: {point}",
                piece.facing
            );
        }
    }
}

/// Every way round it stays in its cells, its bolt of cloth at the back.
#[test]
fn a_tailors_table_stays_in_its_cells_with_its_cloth_at_the_back() {
    for facing in SIDES {
        let piece = bench(facing);
        let parts = parts(&piece);
        stays_in_its_cells(&piece, &parts);
        let frame = Frame::of(&piece, DrawOrigin::default());
        let bolt = parts.iter().find(|p| p.high.y == BOLT_TOP).expect("a bolt");
        assert!(
            ahead(&piece, frame.place(bolt.middle())) < 0.0,
            "{facing:?}"
        );
    }
}

/// Every tool lies in its own place in front, within its cells.
#[test]
fn every_tool_has_its_own_place_in_front() {
    for facing in SIDES {
        let piece = bench(facing);
        let mut places: Vec<Vec3> = Vec::new();
        for kind in TAILOR_TABLE_TOOLS {
            let (at, room) = tool_spot(&piece, DrawOrigin::default(), kind).expect("a place");
            assert!(room > CELL_SIZE * 0.2, "{kind:?}");
            assert!(ahead(&piece, at) > 0.0, "{facing:?} {kind:?}");
            let covers = piece.cells().any(|(x, y)| {
                (at.x / CELL_SIZE - x as f32).abs() <= 0.5
                    && (at.z / CELL_SIZE - y as f32).abs() <= 0.5
            });
            assert!(covers, "{facing:?} {kind:?} at {at}");
            assert!(places.iter().all(|other| other.distance(at) > room * 0.9));
            places.push(at);
        }
    }
}
