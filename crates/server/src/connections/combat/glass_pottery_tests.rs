//! Glassblowing and pottery through a connected client (glass and pottery
//! plan PR 4): a Glass Furnace never melting while cold, then lit and fed
//! with kindling as a hearth and melting Sand, Soda and Lime into clear
//! glass with its Glass Pot; a cup thrown at a Potter's Wheel into
//! Greenware, Throwing learned there; Greenware fired at a lit Kiln into a
//! cup, Firing learned there.

use shared::ability::Ability;
use shared::campfire::feed_ticks;
use shared::craft::Draft;
use shared::crafting_bench::Craft;
use shared::door::Side;
use shared::facing::Heading;
use shared::furniture::{Furniture, Material, Piece, Stone, Wood};
use shared::glassblowing::{GlassJob, GlassblowingOrder, MELTING};
use shared::id::{Id, stand_ins};
use shared::item::{Item, ItemKind, Quality, StackLimits};
use shared::item_form::RollRequest;
use shared::material::Material as Stuff;
use shared::pottery::{
    FIRING, Forming, PotJob, PotStep, PotteryOrder, THROWING, Tool, clay_use, form, plan_forming,
};
use shared::protocol::{BenchAsk, ClientMessage, Crafted, DevBench, Landed, ServerMessage};
use shared::site::{DevArea, DevLayout, DevMobs};
use shared::skill::{SkillId, Skills};
use shared::stock::{Stock, StockForm, new_item};
use shared::vessel::VesselKind;
use shared::woodcutting::new_kindling;

use super::tests::{received, run};
use crate::connections::tests::TestClient;

/// Long enough for any one run here untrained (a melt of 2.8 kg is 120 s).
const RUN_TICKS: u64 = 160 * 20;

pub(super) fn give(test: &mut TestClient, item: Item) {
    let given = (test.client.inventory).give(item, StackLimits::NONE, &mut stand_ins());
    assert!(given.is_ok());
}

fn counted(kind: ItemKind, count: u32, id: u128) -> Item {
    let mut item = Item::new(Id::for_test(id), kind);
    item.count = count;
    item
}

pub(super) fn clay(grams: u32, id: u128) -> Item {
    let form = StockForm {
        stock: Stock::Clay,
        material: Stuff::Earthenware,
        source: None,
        weave: None,
        grams,
        wood: None,
        pattern: None,
        textile: None,
    };
    new_item(form, Quality::Common, Id::for_test(id), None)
}

fn cup() -> Draft {
    let request = RollRequest {
        vessel: Some(VesselKind::Cup),
        ..RollRequest::NONE
    };
    Draft::new(ItemKind::Vessel, None, request)
}

/// A client in an empty Dev Area, facing north from `(7, 11)` at a `craft`
/// bench starting at `(6, 10)` (or at `(7, 10)` alone, a 1 × 1 one).
pub(super) fn at_a_bench(craft: Craft) -> TestClient {
    let mut test = TestClient::new();
    test.send(&[ClientMessage::DevGenerateArea(DevArea {
        size: 32,
        layout: DevLayout::Empty,
        mobs: DevMobs::None,
        seed: 3,
    })]);
    let long = craft.length();
    let piece = Piece {
        at: if long > 1 { (6, 10) } else { (7, 10) },
        size: (long, 1),
        facing: Side::South,
        // The Potter's Wheel is wooden, the furnace and kiln stone.
        material: match craft {
            Craft::PottersWheel => Material::Wood(Wood::Oak),
            _ => Material::Stone(Stone::Granite),
        },
        furniture: Furniture::CraftingBench { craft },
    };
    test.send(&[ClientMessage::Bench(BenchAsk::Dev(DevBench {
        piece,
        tools: Vec::new(),
    }))]);
    crate::sites::share_furniture(std::slice::from_mut(&mut test.client), &mut test.world);
    test.send(&[
        ClientMessage::DevTeleport { x: 7, y: 11 },
        ClientMessage::Face(Heading::NORTH),
    ]);
    received(&mut test);
    test
}

/// Lights the bench faced with a piece of kindling, as a hearth.
pub(super) fn light(test: &mut TestClient) {
    give(test, new_kindling(Stuff::Pine, 1, Id::for_test(5), None));
    assert!((test.client.sheet.abilities).learn_from(&test.client.inventory));
    test.send(&[ClientMessage::UseAbility {
        ability: Ability::MakeCampfire,
        target: None,
    }]);
    run(test, feed_ticks() + 1, false);
    assert_eq!(
        test.client.inventory.count_of(ItemKind::Kindling),
        0,
        "fed in"
    );
}

fn practised(test: &TestClient, path: &str) -> bool {
    let skill = SkillId::find(path).unwrap();
    test.client.sheet.skills.practice(skill) > 0
}

/// What landed since last asked, glass's or pottery's.
fn landed(test: &mut TestClient) -> Vec<(Crafted, u32)> {
    (received(test).into_iter())
        .filter_map(|message| match message {
            ServerMessage::AbilityLanded {
                landed: Landed::Glass { made, left } | Landed::Pottery { made, left },
                ..
            } => Some((made, left)),
            _ => None,
        })
        .collect()
}

/// Whether one run landed: made of `kind`, or failed.
fn made_one(made: &[(Crafted, u32)], kind: ItemKind) -> bool {
    match made {
        [(Crafted::Made { kind: made, .. }, 0)] => *made == kind,
        [(Crafted::Failed, 0)] => true,
        _ => false,
    }
}

fn soda_melt() -> GlassblowingOrder {
    GlassblowingOrder {
        job: GlassJob::Melt {
            sand: 2,
            lime: 2,
            flux: Some(Id::for_test(51)),
            cullet: Vec::new(),
            colourant: None,
        },
        bench: Some((7, 10)),
        count: 1,
    }
}

fn at_a_glass_furnace() -> TestClient {
    let mut test = at_a_bench(Craft::GlassFurnace);
    give(&mut test, counted(ItemKind::Sand, 2, 50));
    give(&mut test, counted(ItemKind::Soda, 2, 51));
    give(&mut test, counted(ItemKind::Lime, 2, 52));
    let pot =
        shared::crafting_bench::new_tool(Id::for_test(53), ItemKind::GlassPot, Quality::Common);
    give(&mut test, pot);
    test
}

#[test]
fn a_cold_glass_furnace_never_melts() {
    let mut test = at_a_glass_furnace();
    test.send(&[ClientMessage::Glassblow(soda_melt())]);
    run(&mut test, RUN_TICKS, false);
    assert!(landed(&mut test).is_empty(), "never begun");
    assert_eq!(test.client.inventory.count_of(ItemKind::Sand), 2);
}

#[test]
fn sand_soda_and_lime_melt_into_glass_at_a_lit_furnace() {
    let mut test = at_a_glass_furnace();
    light(&mut test);
    test.send(&[ClientMessage::Glassblow(soda_melt())]);
    run(&mut test, RUN_TICKS, false);
    let made = landed(&mut test);
    assert!(made_one(&made, Stock::Glass.kind()), "one run: {made:?}");
    // A failure gives half of each back.
    let left = u32::from(matches!(made[0].0, Crafted::Failed));
    for kind in [ItemKind::Sand, ItemKind::Soda, ItemKind::Lime] {
        assert_eq!(test.client.inventory.count_of(kind), left, "{kind:?} used");
    }
    assert!(practised(&test, MELTING));
}

#[test]
fn a_cup_is_thrown_at_a_potters_wheel_and_throwing_learned() {
    let mut test = at_a_bench(Craft::PottersWheel);
    give(&mut test, clay(2000, 60));
    assert!(!practised(&test, THROWING));
    let order = PotteryOrder {
        draft: cup(),
        steps: vec![Tool::Wheel],
        job: PotJob::Form {
            clay: Id::for_test(60),
            sand: 0,
            grog: 0,
        },
        bench: Some((7, 10)),
        count: 1,
    };
    test.send(&[ClientMessage::Pottery(order)]);
    run(&mut test, RUN_TICKS, false);
    let made = landed(&mut test);
    assert!(made_one(&made, ItemKind::WorkPiece), "one run: {made:?}");
    let left = test.client.inventory.find(Id::for_test(60));
    assert!(
        left.is_none_or(|clay| clay.stock().unwrap().grams < 2000),
        "clay used"
    );
    assert!(practised(&test, THROWING), "learned at the wheel");
}

/// The cup's Greenware, with id 70.
fn greenware() -> Item {
    let (draft, lump) = (cup(), clay(2000, 61));
    let row = [PotStep {
        tool: Tool::Wheel,
        quality: None,
    }];
    let forming = Forming {
        draft: &draft,
        steps: &row,
        clay: &lump,
        sand: 0,
        grog: 0,
        wheel: true,
    };
    let piece = Id::for_test(70);
    let used = clay_use(&forming, piece).unwrap();
    let planned = plan_forming(&forming, &Skills::default());
    form(
        &forming,
        used,
        planned.history,
        Quality::Common,
        (piece, piece),
        None,
    )
    .unwrap()
}

#[test]
fn greenware_is_fired_at_a_lit_kiln_and_firing_learned() {
    let mut test = at_a_bench(Craft::Kiln);
    give(&mut test, greenware());
    light(&mut test);
    let order = PotteryOrder {
        draft: cup(),
        steps: vec![Tool::Kiln],
        job: PotJob::Fire {
            greenware: Id::for_test(70),
            glaze: None,
            colourant: None,
        },
        bench: Some((7, 10)),
        count: 1,
    };
    test.send(&[ClientMessage::Pottery(order)]);
    run(&mut test, RUN_TICKS, false);
    let made = landed(&mut test);
    assert!(made_one(&made, ItemKind::Vessel), "one run: {made:?}");
    assert!(
        test.client.inventory.find(Id::for_test(70)).is_none(),
        "fired"
    );
    assert!(practised(&test, FIRING), "learned at the kiln");
}
