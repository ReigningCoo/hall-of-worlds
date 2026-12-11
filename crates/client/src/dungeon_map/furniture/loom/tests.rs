use crate::common::DrawOrigin;
use bevy::prelude::*;
use shared::crafting_bench::Craft;
use shared::door::Side;
use shared::furniture::{Furniture, Material, Piece, Wood};

use super::super::frame::Frame;
use super::{FRAME_TOP, WARP, parts};
use crate::dungeon_map::CELL_SIZE;

fn bench(facing: Side) -> Piece {
    let long = Craft::Loom.length();
    let size = match facing {
        Side::North | Side::South => (long, 1),
        Side::East | Side::West => (1, long),
    };
    Piece {
        at: (2, 3),
        size,
        facing,
        material: Material::Wood(Wood::Oak),
        furniture: Furniture::CraftingBench { craft: Craft::Loom },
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

/// Every way round it stays in its cells, its warp beam at the back and its
/// cloth at the front.
#[test]
fn a_loom_stays_in_its_cells_its_warp_running_to_the_front() {
    for facing in SIDES {
        let piece = bench(facing);
        let parts = parts(&piece);
        stays_in_its_cells(&piece, &parts);
        let frame = Frame::of(&piece, DrawOrigin::default());
        let top = parts.iter().map(|p| p.high.y).fold(0.0, f32::max);
        assert_eq!(top, FRAME_TOP);
        let beam = parts
            .iter()
            .find(|p| p.high.y == WARP)
            .expect("the warp beam");
        let breast = (parts.iter())
            .find(|p| (p.high.y - WARP - CELL_SIZE * 0.01).abs() < 0.0001)
            .expect("the breast beam");
        let beam = ahead(&piece, frame.place(beam.middle()));
        let breast = ahead(&piece, frame.place(breast.middle()));
        assert!(beam < 0.0 && breast > 0.0, "{facing:?}: {beam} {breast}");
    }
}
