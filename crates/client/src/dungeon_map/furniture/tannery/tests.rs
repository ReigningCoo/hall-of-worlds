use shared::crafting_bench::Craft;
use shared::door::Side;
use shared::furniture::{Furniture, Material, Piece, Wood};

use super::super::frame::Frame;
use super::{RIM, parts};

fn tannery(facing: Side) -> Piece {
    let size = match facing {
        Side::North | Side::South => (3, 1),
        Side::East | Side::West => (1, 3),
    };
    Piece {
        at: (2, 3),
        size,
        facing,
        material: Material::Wood(Wood::Oak),
        furniture: Furniture::CraftingBench {
            craft: Craft::Tannery,
        },
    }
}

/// Every way round it stays in its cells (its iron bands a hair proud of
/// the Vat), with the Vat's rim the tallest thing.
#[test]
fn a_tannery_stays_in_its_cells() {
    for facing in [Side::North, Side::East, Side::South, Side::West] {
        let piece = tannery(facing);
        let (length, width) = Frame::of(&piece).size(&piece);
        let parts = parts(&piece);
        assert!(parts.len() > 8, "{facing:?}");
        for part in &parts {
            for point in [part.low, part.high] {
                assert!(
                    (-1.0..=length + 1.0).contains(&point.x)
                        && (-1.0..=width + 1.0).contains(&point.z),
                    "{facing:?}: {point}"
                );
                assert!(point.y <= RIM + 0.001, "{facing:?}: {point}");
            }
        }
    }
}
