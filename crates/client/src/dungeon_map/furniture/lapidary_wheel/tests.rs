use shared::crafting_bench::Craft;
use shared::door::Side;
use shared::furniture::{Furniture, Material, Piece, Wood};

use super::super::frame::Frame;
use super::{LAP_TOP, parts};

/// Every way round it stays in its cell, the Lap on top.
#[test]
fn a_lapidary_wheel_stays_in_its_cell() {
    for facing in [Side::North, Side::East, Side::South, Side::West] {
        let piece = Piece {
            at: (2, 3),
            size: (1, 1),
            facing,
            material: Material::Wood(Wood::Oak),
            furniture: Furniture::CraftingBench {
                craft: Craft::LapidaryWheel,
            },
        };
        let (length, width) = Frame::of(&piece).size(&piece);
        let parts = parts(&piece);
        for part in &parts {
            for point in [part.low, part.high] {
                assert!(
                    (0.0..=length).contains(&point.x) && (0.0..=width).contains(&point.z),
                    "{facing:?}: {point}"
                );
            }
        }
        assert!(parts.iter().any(|part| part.high.y == LAP_TOP));
    }
}
