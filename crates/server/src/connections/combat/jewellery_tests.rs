//! Jewellery through a connected client (jewellery plan PR 3): a Jeweller's
//! Bench's furnace lit and fed with kindling as a hearth, a gold ingot cast
//! and hammered into a ring blank at it (the rest of the ingot kept), never
//! begun while the furnace is cold; a rough stone cut at a Lapidary Wheel
//! with Emery from its storage, Gem Cutting learned there.

use shared::ability::Ability;
use shared::campfire::feed_ticks;
use shared::craft::Draft;
use shared::crafting_bench::Craft;
use shared::creature::{CreatureKind, Size};
use shared::door::Side;
use shared::facing::Heading;
use shared::furniture::{Furniture, Material, Piece, Wood};
use shared::id::{Id, stand_ins};
use shared::item::{Item, ItemKind, Quality, StackLimits};
use shared::item_form::{Cut, ItemOrder, OrnamentKind, RollRequest, StrandKind, try_make_item};
use shared::jewellery::{CASTING, FORMING, GEM_CUTTING, JewelleryOrder, Row, Tool};
use shared::material::Material as Metal;
use shared::protocol::{BenchAsk, ClientMessage, DevBench, Jewelled, Landed, ServerMessage};
use shared::rng::Seed;
use shared::site::{DevArea, DevLayout, DevMobs};
use shared::skill::SkillId;
use shared::stock::{Stock, StockForm, new_item};
use shared::woodcutting::new_kindling;

use super::tests::{received, run};
use crate::connections::tests::TestClient;
use crate::sites::{bench_tools, keep_bench};

/// Casting and hammering untrained (45 s and 25 s), and cutting (60 s); a
/// few ticks more each.
const RING_TICKS: u64 = 70 * 20 + 2;
const CUT_TICKS: u64 = 60 * 20 + 2;

pub(super) fn give(test: &mut TestClient, item: Item) {
    let new_id = &mut stand_ins();
    let given = test.client.inventory.give(item, StackLimits::NONE, new_id);
    assert!(given.is_ok());
}

fn stock(stock: Stock, material: Metal, grams: u32, id: u128) -> Item {
    let form = StockForm {
        stock,
        material,
        source: None,
        weave: None,
        grams,
        wood: None,
        pattern: None,
        textile: None,
    };
    new_item(form, Quality::Common, Id::for_test(id), None)
}

fn rough_amethyst(id: u128) -> Item {
    let request = RollRequest {
        gem_material: Some(Metal::Amethyst),
        gem_cut: Some(Cut::Uncut),
        ..RollRequest::NONE
    };
    let order = ItemOrder {
        size: Some(Size::Medium),
        request,
        ..ItemOrder::plain(ItemKind::Gem, Quality::Common)
    };
    let (seed, id) = (Seed::new(7), Id::for_test(id));
    try_make_item(
        &order,
        CreatureKind::Human,
        id,
        seed,
        None,
        &mut stand_ins(),
    )
    .unwrap()
}

/// A client in an empty Dev Area, facing north from `(7, 11)` at a `craft`
/// bench along `(6, 10)` and `(7, 10)` (or at `(7, 10)` alone, a 1 × 1 one)
/// holding `tools`.
pub(super) fn at_a_bench(craft: Craft, tools: &[ItemKind]) -> TestClient {
    let mut test = TestClient::new();
    test.send(&[ClientMessage::DevGenerateArea(DevArea {
        size: 32,
        layout: DevLayout::Empty,
        mobs: DevMobs::None,
        seed: 3,
    })]);
    let long = craft.length() > 1;
    let piece = Piece {
        at: if long { (6, 10) } else { (7, 10) },
        size: if long { (2, 1) } else { (1, 1) },
        facing: Side::South,
        material: Material::Wood(Wood::Oak),
        furniture: Furniture::CraftingBench { craft },
    };
    let tools = tools.iter().map(|&kind| (kind, Quality::Common)).collect();
    test.send(&[ClientMessage::Bench(BenchAsk::Dev(DevBench {
        piece,
        tools,
    }))]);
    crate::sites::share_furniture(std::slice::from_mut(&mut test.client), &mut test.world);
    test.send(&[
        ClientMessage::DevTeleport { x: 7, y: 11 },
        ClientMessage::Face(Heading::NORTH),
    ]);
    received(&mut test);
    test
}

fn knows(test: &TestClient, path: &str) -> bool {
    test.client.sheet.skills.knows(SkillId::find(path).unwrap())
}

fn practised(test: &TestClient, path: &str) -> bool {
    let skill = SkillId::find(path).unwrap();
    test.client.sheet.skills.practice(skill) > 0
}

/// The `Landed::Jewellery` messages received since last asked.
fn landed(test: &mut TestClient) -> Vec<(Jewelled, u32)> {
    (received(test).into_iter())
        .filter_map(|message| match message {
            ServerMessage::AbilityLanded {
                landed: Landed::Jewellery { made, left },
                ..
            } => Some((made, left)),
            _ => None,
        })
        .collect()
}

/// Whether one run landed: made of `kind`, or failed.
fn made_one(made: &[(Jewelled, u32)], kind: ItemKind) -> bool {
    match made {
        [(Jewelled::Made { kind: made, .. }, 0)] => *made == kind,
        [(Jewelled::Failed, 0)] => true,
        _ => false,
    }
}

/// A gold ring blank cast and hammered at the bench faced.
fn ring_blank() -> JewelleryOrder {
    JewelleryOrder {
        steps: vec![(Tool::Crucible, Row::Top), (Tool::Hammer, Row::Top)],
        draft: Some(Draft::new(
            ItemKind::Ring,
            Some(Size::Medium),
            RollRequest::NONE,
        )),
        top: Some(Id::for_test(50)),
        bottom: None,
        gems: Vec::new(),
        abrasive: None,
        cut: None,
        potion: None,
        bench: Some((7, 10)),
        count: 1,
    }
}

fn at_a_jewellers_bench() -> TestClient {
    let tools = [ItemKind::SmithsCrucible, ItemKind::JewellersHammer];
    let mut test = at_a_bench(Craft::JewellersBench, &tools);
    give(&mut test, stock(Stock::Ingot, Metal::Gold, 500, 50));
    test
}

#[test]
fn a_cold_furnace_never_begins_a_cast() {
    let mut test = at_a_jewellers_bench();
    test.send(&[ClientMessage::Jewellery(ring_blank())]);
    run(&mut test, RING_TICKS, false);
    assert!(landed(&mut test).is_empty(), "never begun");
    let gold = test.client.inventory.find(Id::for_test(50)).unwrap();
    assert_eq!(gold.stock().unwrap().grams, 500, "the gold kept whole");
}

#[test]
fn a_ring_blank_is_cast_at_a_jewellers_bench_lit_with_kindling() {
    let mut test = at_a_jewellers_bench();
    light(&mut test);
    assert_eq!(
        test.client.inventory.count_of(ItemKind::Kindling),
        0,
        "fed in"
    );
    test.send(&[ClientMessage::Jewellery(ring_blank())]);
    run(&mut test, RING_TICKS, false);
    let made = landed(&mut test);
    assert!(made_one(&made, ItemKind::WorkPiece), "one run: {made:?}");
    let gold = test.client.inventory.find(Id::for_test(50)).unwrap();
    assert!(gold.stock().unwrap().grams < 500, "its gold cast off");
    assert!(practised(&test, CASTING) && practised(&test, FORMING));
}

#[test]
fn a_gem_is_cut_at_a_lapidary_wheel_with_its_stored_emery() {
    let mut test = at_a_bench(Craft::LapidaryWheel, &[]);
    let key = (test.client.visit.as_ref())
        .and_then(|visit| visit.bench_faced(test.client.heading))
        .unwrap()
        .key;
    let mut tools = bench_tools(&mut test.world, key, Craft::LapidaryWheel);
    let emery = stock(Stock::Abrasive, Metal::Emery, 1000, 60);
    assert!(tools.put(emery).is_ok());
    keep_bench(&mut test.world, key, tools);
    give(&mut test, rough_amethyst(61));
    assert!(!knows(&test, GEM_CUTTING));
    let order = JewelleryOrder {
        steps: vec![(Tool::Lap, Row::Top)],
        draft: None,
        top: Some(Id::for_test(61)),
        abrasive: Some(Id::for_test(60)),
        cut: Some(Cut::Cabochon),
        ..ring_blank()
    };
    test.send(&[ClientMessage::Jewellery(order)]);
    run(&mut test, CUT_TICKS, false);
    assert!(knows(&test, GEM_CUTTING), "learned at the wheel");
    let made = landed(&mut test);
    assert!(made_one(&made, ItemKind::Gem), "one run: {made:?}");
    assert!(
        test.client.inventory.find(Id::for_test(61)).is_none(),
        "the rough used"
    );
    let tools = bench_tools(&mut test.world, key, Craft::LapidaryWheel);
    let left = tools
        .storage()
        .iter()
        .find(|item| item.id == Id::for_test(60));
    assert!(
        left.unwrap().stock().unwrap().grams < 1000,
        "its emery used"
    );
}

/// Lights the bench's furnace with kindling.
fn light(test: &mut TestClient) {
    give(test, new_kindling(Metal::Pine, 1, Id::for_test(5), None));
    assert!((test.client.sheet.abilities).learn_from(&test.client.inventory));
    test.send(&[ClientMessage::UseAbility {
        ability: Ability::MakeCampfire,
        target: None,
    }]);
    run(test, feed_ticks() + 1, false);
}

/// A charm cast with its cord put in but not joined yet leaves the cord.
#[test]
fn a_cord_is_kept_until_its_necklace_is_finished() {
    let mut test = at_a_jewellers_bench();
    light(&mut test);
    give(
        &mut test,
        Item::new(Id::for_test(51), ItemKind::LeatherCord),
    );
    let request = RollRequest {
        strand: Some(StrandKind::Cord),
        ornament: Some(OrnamentKind::Charm),
        ..RollRequest::NONE
    };
    let order = JewelleryOrder {
        steps: vec![(Tool::Crucible, Row::Bottom)],
        draft: Some(Draft::new(ItemKind::Necklace, None, request)),
        top: Some(Id::for_test(51)),
        bottom: Some(Id::for_test(50)),
        ..ring_blank()
    };
    test.send(&[ClientMessage::Jewellery(order)]);
    run(&mut test, RING_TICKS, false);
    let made = landed(&mut test);
    assert!(made_one(&made, ItemKind::WorkPiece), "one run: {made:?}");
    let cord = test.client.inventory.find(Id::for_test(51));
    assert!(cord.is_some(), "the cord kept");
}
