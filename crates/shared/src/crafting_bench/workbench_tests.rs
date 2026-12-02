//! Workbenches (woodwork plan PR 1): their tools, what they take, where they
//! go, what they start with and towns' virtual one.

use super::*;
use crate::creature::Size;
use crate::door::Side;
use crate::furniture::{Furniture, Material, Piece, Wood, footprint};
use crate::id::Id;
use crate::item::{Item, ItemKind, Quality};
use crate::item_form::{Limits, give_commission};
use crate::poi::PoiKind;
use crate::rng::Seed;
use crate::site::Site;

fn made(name: &str, id: u128) -> Item {
    let mut item = Item::new(Id::for_test(id), ItemKind::CopperCoin);
    assert!(
        give_commission(&mut item, name, Size::Medium, &Limits::NONE),
        "{name}"
    );
    item
}

fn workbench_piece() -> Piece {
    let furniture = Furniture::CraftingBench {
        craft: Craft::Workbench,
    };
    Piece {
        at: (1, 1),
        size: footprint(furniture, (2, 1), Side::South),
        facing: Side::South,
        material: Material::Wood(Wood::Oak),
        furniture,
    }
}

#[test]
fn a_workbench_is_wooden_two_long_and_holds_the_tools() {
    let craft = Craft::Workbench;
    assert_eq!((craft.length(), craft.name()), (2, "Workbench"));
    assert!(!craft.is_hearth() && !craft.is_fired() && !craft.has_storage());
    assert_eq!(craft.tools(), WORKBENCH_TOOLS);
    assert_eq!(
        Craft::ALL.last(),
        Some(&Craft::Workbench),
        "new crafts last"
    );
    assert!(workbench_piece().is_well_made());
}

#[test]
fn a_workbench_takes_only_one_handed_axes_and_the_mallet() {
    let mut bench = BenchTools::new(Craft::Workbench);
    for (n, kind) in [ItemKind::Saw, ItemKind::Froe, ItemKind::Chisel]
        .into_iter()
        .enumerate()
    {
        assert_eq!(
            bench.put(Item::new(Id::for_test(n as u128), kind)),
            Ok(None)
        );
    }
    assert_eq!(bench.put(made("Mallet", 10)), Ok(None));
    assert_eq!(bench.put(made("Hammer", 11)), Err(NotTaken));
    assert_eq!(bench.put(made("Hatchet", 12)), Ok(None));
    assert_eq!(bench.put(made("Dane Axe", 13)), Err(NotTaken), "two-handed");
    assert_eq!(
        bench.put(Item::new(Id::for_test(14), ItemKind::Pan)),
        Err(NotTaken)
    );
    let kinds: Vec<_> = bench.tools().iter().map(|tool| tool.kind).collect();
    use ItemKind::{Axe, Chisel, Froe, Hammer, Saw};
    assert_eq!(
        kinds,
        [Saw, Axe, Froe, Chisel, Hammer],
        "in the craft's order"
    );
}

#[test]
fn new_tools_make_the_mallet() {
    let mallet = new_tool(Id::for_test(1), ItemKind::Hammer, Quality::Rare);
    assert!(crate::woodwork::is_mallet(&mallet));
    assert_eq!(mallet.quality, Some(Quality::Rare));
    let saw = new_tool(Id::for_test(2), ItemKind::Saw, Quality::Common);
    assert_eq!(saw.kind, ItemKind::Saw);
}

#[test]
fn workbenches_start_with_a_saw_and_a_mallet_they_take() {
    let piece = workbench_piece();
    for n in 0..20 {
        let tools = starting_tools(PoiKind::Farm, Seed::new(n), 0, &piece);
        let kinds: Vec<_> = tools.iter().map(|&(kind, _)| kind).collect();
        assert!(kinds.contains(&ItemKind::Saw) && kinds.contains(&ItemKind::Hammer));
        let mut bench = BenchTools::new(Craft::Workbench);
        for (i, &(kind, quality)) in tools.iter().enumerate() {
            let tool = new_tool(Id::for_test(i as u128 + 100 * u128::from(n)), kind, quality);
            assert_eq!(bench.put(tool), Ok(None), "{kind:?}");
        }
    }
}

#[test]
fn workbenches_stand_in_wooden_buildings_farms_towers_and_castles() {
    assert_eq!(workbench_percent(PoiKind::HerbalistHut), 0);
    assert_eq!(workbench_percent(PoiKind::Hamlet), 0);
    assert!(workbench_percent(PoiKind::Farm) > 0);
    assert_eq!(bench_percent(Craft::Workbench, PoiKind::WoodenTower), 60);
    let has = |kind: PoiKind| {
        (0..30).any(|n| {
            let site = Site::new(kind, Seed::new(n * 7919 + 101));
            (0..site.levels()).any(|index| {
                site.level(index).level.furniture().any(|piece| {
                    piece.furniture
                        == Furniture::CraftingBench {
                            craft: Craft::Workbench,
                        }
                })
            })
        })
    };
    assert!(has(PoiKind::Castle));
    assert!(!has(PoiKind::StoneCottage));
}

#[test]
fn towns_give_a_virtual_workbench() {
    assert!(town_workbench(PoiKind::Village));
    assert!(!town_workbench(PoiKind::Farm));
    assert_eq!(town_workbench_tools(), WORKBENCH_TOOLS);
}

#[test]
fn a_new_axe_for_a_workbench_is_one_handed() {
    let axe = new_tool(Id::for_test(5), ItemKind::Axe, Quality::Common);
    assert_eq!(
        crate::woodwork::Tool::of_item(&axe),
        Some(crate::woodwork::Tool::Axe)
    );
}
