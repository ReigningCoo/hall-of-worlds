use crate::common::DrawOrigin;
use bevy::prelude::*;
use shared::crafting_bench::{Craft, WORKBENCH_TOOLS};
use shared::door::Side;
use shared::furniture::{Furniture, Material, Piece, Wood};

use super::super::TABLE_TOP;
use super::super::frame::Frame;
use super::{HEADSTOCK_TOP, parts, tool_spot};
use crate::dungeon_map::CELL_SIZE;

fn workbench(facing: Side) -> Piece {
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
            craft: Craft::Workbench,
        },
    }
}

const SIDES: [Side; 4] = [Side::North, Side::East, Side::South, Side::West];

/// Every way round it stays in its cells, its lathe at the back.
#[test]
fn a_workbench_stays_in_its_cells_with_its_lathe_at_the_back() {
    for facing in SIDES {
        let piece = workbench(facing);
        let frame = Frame::of(&piece, DrawOrigin::default());
        let (length, width) = frame.size(&piece);
        let parts = parts(&piece);
        for part in &parts {
            for point in [part.low, part.high] {
                assert!(
                    (0.0..=length).contains(&point.x) && (0.0..=width).contains(&point.z),
                    "{facing:?}: {point}"
                );
            }
        }
        let head = parts
            .iter()
            .find(|p| p.high.y == HEADSTOCK_TOP)
            .expect("a headstock");
        let head = frame.place((head.low + head.high) / 2.0);
        let middle = frame.place(Vec3::new(length, 0.0, width) / 2.0);
        let (dx, dy) = facing.beside((0, 0));
        let ahead = Vec3::new(dx as f32, 0.0, dy as f32);
        assert!((head - middle).dot(ahead) < -CELL_SIZE * 0.2, "{facing:?}");
    }
}

/// Every tool lies in its own place on the top, in front, within its cells.
#[test]
fn every_tool_has_its_own_place_in_front() {
    for facing in SIDES {
        let piece = workbench(facing);
        let frame = Frame::of(&piece, DrawOrigin::default());
        let (length, width) = frame.size(&piece);
        let middle = frame.place(Vec3::new(length, 0.0, width) / 2.0);
        let (dx, dy) = facing.beside((0, 0));
        let ahead = Vec3::new(dx as f32, 0.0, dy as f32);
        let mut places: Vec<Vec3> = Vec::new();
        for kind in WORKBENCH_TOOLS {
            let (at, room) = tool_spot(&piece, DrawOrigin::default(), kind).expect("a place");
            assert_eq!(at.y, TABLE_TOP, "{kind:?}");
            assert!(room > CELL_SIZE * 0.3, "{kind:?}");
            assert!((at - middle).dot(ahead) > 0.0, "{facing:?} {kind:?}");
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
