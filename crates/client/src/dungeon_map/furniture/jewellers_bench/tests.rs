use crate::common::DrawOrigin;
use bevy::prelude::*;
use shared::crafting_bench::{Craft, JEWELLERS_BENCH_TOOLS};
use shared::door::Side;
use shared::furniture::{Furniture, Material, Piece, Wood};

use super::super::frame::Frame;
use super::{COALS_TOP, fire_spot, parts, tool_spot};
use crate::dungeon_map::CELL_SIZE;

fn bench(facing: Side) -> Piece {
    let size = match facing {
        Side::North | Side::South => (2, 1),
        Side::East | Side::West => (1, 2),
    };
    Piece {
        at: (2, 3),
        size,
        facing,
        material: Material::Wood(Wood::Oak),
        furniture: Furniture::CraftingBench {
            craft: Craft::JewellersBench,
        },
    }
}

const SIDES: [Side; 4] = [Side::North, Side::East, Side::South, Side::West];

/// Whether a point in the world lies over one of the bench's cells.
fn covers(piece: &Piece, at: Vec3) -> bool {
    piece.cells().any(|(x, y)| {
        (at.x / CELL_SIZE - x as f32).abs() <= 0.5 && (at.z / CELL_SIZE - y as f32).abs() <= 0.5
    })
}

/// Which way the bench faces, away from the wall, in the world.
fn ahead(facing: Side) -> Vec3 {
    let (dx, dy) = facing.beside((0, 0));
    Vec3::new(dx as f32, 0.0, dy as f32)
}

/// Every way round it stays in its cells, the furnace's fire at the back.
#[test]
fn a_jewellers_bench_stays_in_its_cells_with_its_furnace_at_the_back() {
    for facing in SIDES {
        let piece = bench(facing);
        let frame = Frame::of(&piece, DrawOrigin::default());
        let (length, width) = frame.size(&piece);
        for part in parts(&piece) {
            for point in [part.low, part.high] {
                assert!(
                    (0.0..=length).contains(&point.x) && (0.0..=width).contains(&point.z),
                    "{facing:?}: {point}"
                );
            }
        }
        let fire = fire_spot(&piece, DrawOrigin::default());
        assert_eq!(fire.y, COALS_TOP, "{facing:?}");
        assert!(covers(&piece, fire), "{facing:?} fire at {fire}");
        let middle = frame.place(Vec3::new(length, 0.0, width) / 2.0);
        assert!((fire - middle).dot(ahead(facing)) < 0.0, "{facing:?}");
    }
}

/// Every tool has its own place within the bench's cells, the small ones in
/// front and clear of each other.
#[test]
fn every_tool_has_its_own_place() {
    for facing in SIDES {
        let piece = bench(facing);
        let frame = Frame::of(&piece, DrawOrigin::default());
        let (length, width) = frame.size(&piece);
        let middle = frame.place(Vec3::new(length, 0.0, width) / 2.0);
        let fire = fire_spot(&piece, DrawOrigin::default());
        let mut places: Vec<Vec3> = Vec::new();
        for kind in JEWELLERS_BENCH_TOOLS {
            let (at, room) = tool_spot(&piece, DrawOrigin::default(), kind).expect("a place");
            assert!(covers(&piece, at), "{facing:?} {kind:?} at {at}");
            assert!(room > CELL_SIZE * 0.2, "{kind:?}");
            let front = (at - middle).dot(ahead(facing)) > 0.0;
            assert_eq!(front, kind.is_jewellery_tool(), "{facing:?} {kind:?}");
            assert!(places.iter().all(|other| other.distance(at) > room * 0.8));
            assert!(fire.distance(at) > CELL_SIZE * 0.2, "{kind:?} in the fire");
            places.push(at);
        }
    }
}
