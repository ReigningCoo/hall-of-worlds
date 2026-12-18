//! A hireling kept at the inn mends its own things with a whetstone from
//! its owner's room chest, while its owner is away in a castle.

use shared::chest::{Chest, Storage, Stored};
use shared::companion::CompanionKind;
use shared::creature::CreatureKind;
use shared::durability::{Condition, FULL};
use shared::id::Id;
use shared::item::{Item, ItemKind, StackLimits};
use shared::rng::Seed;

use super::work_on;
use crate::TICKS_PER_SECOND;
use crate::companions::tests::kept;
use crate::companions::{Rolled, give};
use crate::connections::tests::TestClient;

/// A player in a castle with a hireling kept at the inn, carrying a dull
/// sword, and a whetstone in their room chest.
fn kept_at_inn() -> (TestClient, (i64, i64)) {
    let mut test = TestClient::new();
    test.enter_a_castle();
    let rolled = Rolled::new(CreatureKind::Human, Seed::new(11));
    let given = (rolled, CompanionKind::Hireling, "Tom".to_owned());
    give(&mut test.client, &test.world, given, None).expect("given");
    kept(&mut test);
    test.client.companions.kept[0].save.at_inn = true;
    kept(&mut test);
    let mut sword = Item::new(Id::for_test(80), ItemKind::Sword);
    sword.condition = Condition::new(4_000, FULL);
    let gear = test.client.companions.kept[0]
        .save
        .gear
        .as_mut()
        .expect("gear");
    gear.give(sword, StackLimits::default(), &mut crate::ids::new_id)
        .expect("room");
    let at = crate::quests::tutorial::own_chest(Default::default()).expect("a chest");
    let mut stored = Stored::new(Storage::Chest(Chest::Large));
    stored
        .put(Item::new(Id::for_test(81), ItemKind::Whetstone))
        .unwrap();
    test.client.inn.room.stores.insert(at, stored);
    (test, at)
}

fn sword_now(test: &TestClient) -> u16 {
    let gear = test.client.companions.kept[0].save.gear.as_ref().unwrap();
    gear.find(Id::for_test(80)).unwrap().condition.now
}

#[test]
fn it_sharpens_its_sword_with_the_chests_whetstone_once_its_time_is_up() {
    let (mut test, at) = kept_at_inn();
    let skills = test.client.companions.kept[0].save.skills.clone();
    let tick = test.world.action_clock.ticks();
    work_on(&mut test.client, &mut test.world, 0, tick);
    assert_eq!(sword_now(&test), 4_000, "no time worked yet");
    test.client.companions.kept[0].mending = 60 * TICKS_PER_SECOND as u64;
    work_on(&mut test.client, &mut test.world, 0, tick);
    assert!(sword_now(&test) > 4_000);
    let stored = &test.client.inn.room.stores[&at];
    let whetstone = stored.items().find(|item| item.id == Id::for_test(81));
    assert!(whetstone.expect("put back").condition.now < FULL, "worn");
    assert_ne!(
        test.client.companions.kept[0].save.skills, skills,
        "practised"
    );
    assert!(test.client.unsaved);
}

#[test]
fn without_a_tool_nothing_is_mended() {
    let (mut test, at) = kept_at_inn();
    test.client.inn.room.stores.remove(&at);
    test.client.companions.kept[0].mending = 60 * TICKS_PER_SECOND as u64;
    let tick = test.world.action_clock.ticks();
    work_on(&mut test.client, &mut test.world, 0, tick);
    assert_eq!(sword_now(&test), 4_000);
    assert_eq!(
        test.client.companions.kept[0].mending, 0,
        "nothing to work on"
    );
}
