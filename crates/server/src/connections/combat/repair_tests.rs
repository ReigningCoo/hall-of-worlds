//! Repair through a connected client (durability plan PR 5): a worn sword
//! sharpened on a carried Whetstone, the stone worn and Precision
//! practised; a Forge's worn Anvil cleaned back to its ceiling for nothing.

use shared::ability::Ability;
use shared::crafting_bench::Craft;
use shared::door::Side;
use shared::durability::{CLEAN_SECONDS, Condition, FULL};
use shared::facing::Heading;
use shared::furniture::{Furniture, Material, Piece, Stone};
use shared::id::Id;
use shared::item::{Item, ItemKind, Quality, StackLimits};
use shared::protocol::{BenchAsk, ClientMessage, DevBench, Landed, ServerMessage};
use shared::site::{DevArea, DevLayout, DevMobs};
use shared::skill::SkillId;

use super::tests::{received, run};
use crate::connections::tests::TestClient;

/// Long enough for any repair (5 s and 25 s more for the whole 100%).
const REPAIR_TICKS: u64 = 31 * 20;

/// A client in an empty Dev Area, facing north from `(7, 11)`, with a
/// Forge along `(6, 10)` to `(7, 10)` holding `tools` if any, who knows
/// Repair.
fn at_work(forge: Option<Vec<(ItemKind, Quality)>>) -> TestClient {
    let mut test = TestClient::new();
    test.send(&[ClientMessage::DevGenerateArea(DevArea {
        size: 32,
        layout: DevLayout::Empty,
        mobs: DevMobs::None,
        seed: 3,
    })]);
    if let Some(tools) = forge {
        let piece = Piece {
            at: (6, 10),
            size: (2, 1),
            facing: Side::South,
            material: Material::Stone(Stone::Granite),
            furniture: Furniture::CraftingBench {
                craft: Craft::Forge,
            },
        };
        test.send(&[ClientMessage::Bench(BenchAsk::Dev(DevBench {
            piece,
            tools,
        }))]);
        crate::sites::share_furniture(std::slice::from_mut(&mut test.client), &mut test.world);
    }
    test.send(&[
        ClientMessage::DevTeleport { x: 7, y: 11 },
        ClientMessage::Face(Heading::NORTH),
    ]);
    test.client.sheet.abilities.learn(Ability::Repair);
    received(&mut test);
    test
}

fn worn(kind: ItemKind, id: u128, now: u16) -> Item {
    let mut item = Item::new(Id::for_test(id), kind);
    item.condition = Condition::new(now, FULL);
    item
}

fn give(test: &mut TestClient, item: Item) {
    let new_id = &mut shared::id::stand_ins();
    assert!(
        (test.client.inventory)
            .give(item, StackLimits::NONE, new_id)
            .is_ok()
    );
}

fn repaired(messages: &[ServerMessage]) -> Option<u16> {
    messages.iter().find_map(|message| match message {
        ServerMessage::AbilityLanded {
            landed: Landed::Repaired { now },
            ..
        } => Some(*now),
        _ => None,
    })
}

fn repair(item: Option<Id>) -> ClientMessage {
    ClientMessage::UseAbility {
        ability: Ability::Repair,
        target: item,
    }
}

#[test]
fn a_worn_sword_is_sharpened_on_a_whetstone() {
    let mut test = at_work(None);
    give(&mut test, worn(ItemKind::Sword, 70, 4_000));
    give(&mut test, Item::new(Id::for_test(71), ItemKind::Whetstone));
    test.send(&[repair(None)]);
    run(&mut test, REPAIR_TICKS, false);
    let now = repaired(&received(&mut test)).expect("it landed");
    assert_eq!(now, 7_000, "half what was missing, untrained");
    let inventory = &test.client.inventory;
    assert_eq!(
        inventory.find(Id::for_test(70)).unwrap().condition.now,
        7_000
    );
    assert!(inventory.find(Id::for_test(71)).unwrap().condition.now < FULL);
    let precision = SkillId::find(shared::smithing::PRECISION).unwrap();
    assert!(test.client.sheet.skills.practice(precision) > 0);
}

#[test]
fn nothing_is_repaired_without_a_tool() {
    let mut test = at_work(None);
    give(&mut test, worn(ItemKind::Sword, 70, 4_000));
    test.send(&[repair(Some(Id::for_test(70)))]);
    run(&mut test, REPAIR_TICKS, false);
    assert_eq!(repaired(&received(&mut test)), None);
    let sword = test.client.inventory.find(Id::for_test(70)).unwrap();
    assert_eq!(sword.condition.now, 4_000);
}

#[test]
fn a_forge_anvil_is_cleaned_for_nothing() {
    let mut test = at_work(Some(vec![(ItemKind::Anvil, Quality::Common)]));
    let bench = test
        .client
        .visit
        .as_ref()
        .unwrap()
        .bench_faced(Heading::NORTH)
        .unwrap();
    let mut tools = crate::sites::bench_tools(&mut test.world, bench.key, bench.craft);
    for _ in 0..50 {
        assert!(tools.wear_tool(|tool| tool.kind == ItemKind::Anvil));
    }
    let anvil = tools.tools()[0].id;
    crate::sites::keep_bench(&mut test.world, bench.key, tools);
    test.send(&[repair(Some(anvil))]);
    run(&mut test, CLEAN_SECONDS * 20 + 2, false);
    assert_eq!(repaired(&received(&mut test)), Some(FULL));
    let tools = crate::sites::bench_tools(&mut test.world, bench.key, bench.craft);
    assert!(tools.tools()[0].condition.is_perfect());
}

#[test]
fn a_sword_lying_in_reach_is_sharpened_where_it_lies() {
    let mut test = at_work(None);
    give(&mut test, worn(ItemKind::Sword, 70, 4_000));
    give(&mut test, Item::new(Id::for_test(71), ItemKind::Whetstone));
    test.send(&[ClientMessage::DropItem {
        item: Id::for_test(70),
    }]);
    assert!(test.client.inventory.find(Id::for_test(70)).is_none());
    test.send(&[repair(Some(Id::for_test(70)))]);
    run(&mut test, REPAIR_TICKS, false);
    assert_eq!(repaired(&received(&mut test)), Some(7_000));
    let lying = crate::ground::lying_stack(&test.client, &mut test.world, Id::for_test(70));
    assert_eq!(lying.expect("still lying").condition.now, 7_000);
}
