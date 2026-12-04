//! Tailoring's benches (tailoring plan PR 4): the Spinning Wheel, Loom and
//! Tailor's Table, their tools and storage, where they go, what they start
//! with and towns' virtual workshop.

use super::*;
use crate::door::Side;
use crate::furniture::{Furniture, Material, Piece, Wood, footprint};
use crate::id::Id;
use crate::item::{Item, ItemKind};
use crate::poi::PoiKind;
use crate::rng::Seed;
use crate::site::Site;

const TAILORING: [Craft; 3] = [Craft::SpinningWheel, Craft::Loom, Craft::TailorTable];

fn piece(craft: Craft) -> Piece {
    let furniture = Furniture::CraftingBench { craft };
    Piece {
        at: (1, 1),
        size: footprint(furniture, (craft.length(), 1), Side::South),
        facing: Side::South,
        material: Material::Wood(Wood::Oak),
        furniture,
    }
}

#[test]
fn tailoring_benches_are_wooden_and_hold_their_tools() {
    let names: Vec<_> = TAILORING.iter().map(|craft| craft.name()).collect();
    assert_eq!(names, ["Spinning Wheel", "Loom", "Tailor's Table"]);
    let lengths: Vec<_> = TAILORING.iter().map(|craft| craft.length()).collect();
    assert_eq!(lengths, [1, 2, 2]);
    for craft in TAILORING {
        assert!(!craft.is_stone() && !craft.is_fired(), "{craft:?}");
        assert!(Craft::ALL.contains(&craft));
    }
    assert_eq!(Craft::SpinningWheel.tools(), SPINNING_WHEEL_TOOLS.to_vec());
    assert!(Craft::Loom.tools().is_empty());
    assert_eq!(Craft::TailorTable.tools(), TAILOR_TABLE_TOOLS.to_vec());
    // Added at the end: every older bench keeps its index.
    assert_eq!(Craft::SpinningWheel.index(), 8);
}

#[test]
fn a_tailors_table_stores_cloth_thread_and_work_pieces_not_food() {
    let mut table = BenchTools::new(Craft::TailorTable);
    for (n, kind) in [ItemKind::Cloth, ItemKind::Thread, ItemKind::WorkPiece]
        .into_iter()
        .enumerate()
    {
        let item = Item::new(Id::for_test(n as u128 + 1), kind);
        assert_eq!(table.put(item), Ok(None), "{kind:?}");
    }
    assert_eq!(table.storage().len(), 3);
    assert_eq!(
        table.put(Item::new(Id::for_test(9), ItemKind::Dish)),
        Err(NotTaken)
    );
    let shears = Item::new(Id::for_test(10), ItemKind::Shears);
    assert_eq!(table.put(shears), Ok(None));
    assert!(table.has(ItemKind::Shears));
    let mut range = BenchTools::new(Craft::Range);
    let cloth = Item::new(Id::for_test(11), ItemKind::Cloth);
    assert_eq!(range.put(cloth), Err(NotTaken));
    let mut loom = BenchTools::new(Craft::Loom);
    let cloth = Item::new(Id::for_test(12), ItemKind::Cloth);
    assert_eq!(loom.put(cloth), Err(NotTaken));
}

#[test]
fn tailoring_benches_start_with_tools_they_take() {
    for craft in TAILORING {
        let piece = piece(craft);
        for n in 0..20 {
            let tools = starting_tools(PoiKind::Castle, Seed::new(n), 0, &piece);
            assert!(
                tools.iter().all(|&(kind, _)| craft.takes(kind)),
                "{craft:?}"
            );
            if craft == Craft::TailorTable {
                let kinds: Vec<_> = tools.iter().map(|&(kind, _)| kind).collect();
                assert!(kinds.contains(&ItemKind::Shears) && kinds.contains(&ItemKind::Needle));
            }
        }
    }
}

#[test]
fn tailoring_benches_stand_in_castles_towers_and_farms() {
    for craft in TAILORING {
        for kind in [PoiKind::Castle, PoiKind::StoneTower, PoiKind::Farm] {
            assert!(bench_percent(craft, kind) > 0, "{craft:?} {kind:?}");
        }
        assert_eq!(bench_percent(craft, PoiKind::HerbalistHut), 0);
        assert_eq!(bench_percent(craft, PoiKind::Village), 0);
    }
    let has = |craft: Craft, kind: PoiKind| {
        (0..30).any(|n| {
            let site = Site::new(kind, Seed::new(n * 7919 + 101));
            (0..site.levels()).any(|index| {
                site.level(index)
                    .level
                    .furniture()
                    .any(|piece| piece.furniture == Furniture::CraftingBench { craft })
            })
        })
    };
    for craft in TAILORING {
        assert!(has(craft, PoiKind::Castle), "{craft:?}");
    }
}

#[test]
fn towns_give_a_virtual_tailors_workshop() {
    assert!(town_tailor(PoiKind::Village) && town_tailor(PoiKind::City));
    assert!(!town_tailor(PoiKind::Castle));
    let tools = town_tailor_tools();
    for kind in SPINNING_WHEEL_TOOLS.iter().chain(&TAILOR_TABLE_TOOLS) {
        assert!(tools.contains(kind), "{kind:?}");
    }
}
