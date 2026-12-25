//! Dying on Hard where nothing left lying would last: what is dropped is in
//! the character's own room at The Way Inn, where they wake.

use shared::difficulty::Difficulty;
use shared::id::Id;
use shared::item::{Item, ItemKind};
use shared::protocol::ClientMessage;
use shared::site::{DevArea, DevLayout, DevMobs};
use shared::spot::Spot;

use super::struck::killed as die;
use crate::connections::tests::TestClient;
use crate::storage::{LevelSave, SiteId};

/// A player on Hard in their first clothes, carrying a stone.
fn on_hard() -> TestClient {
    let mut test = TestClient::new();
    test.client.difficulty = Some(Difficulty::Hard);
    carry_a_stone(&mut test, 1);
    test
}

fn carry_a_stone(test: &mut TestClient, id: u128) {
    let stone = Item::new(Id::for_test(id), ItemKind::Stone);
    let stacks = test.world.stacks;
    (test.client.inventory)
        .give(stone, stacks, &mut crate::ids::new_id)
        .expect("room for a stone");
}

/// Killed where they are, then awake in their bed.
fn dies(test: &mut TestClient) {
    let tick = test.world.action_clock.ticks();
    die(&mut test.client, &mut test.world, tick);
    test.send(&[]);
    assert!(crate::sites::in_inn(&test.client));
}

/// The kinds kept in this copy of an own room, in its stores and on its floor.
fn kinds_in(room: &LevelSave) -> Vec<ItemKind> {
    let stored = room.stores.values().flat_map(|stored| stored.items());
    let lying = room.ground.values().flatten();
    let mut kinds: Vec<_> = stored.chain(lying).map(|item| item.kind).collect();
    kinds.sort_by_key(|kind| format!("{kind:?}"));
    kinds
}

/// What is in their own room, in the inn.
fn kept(test: &TestClient) -> Vec<ItemKind> {
    let id = SiteId::InnRoom(test.client.character_id.unwrap());
    let room = test.world.own_room(id).expect("open while in the inn");
    assert!(room.corpses.is_empty(), "no body there");
    kinds_in(room)
}

const DROPPED: [ItemKind; 3] = [ItemKind::Shoes, ItemKind::Stone, ItemKind::Trousers];

#[test]
fn dying_on_the_world_map_keeps_what_is_dropped_in_their_room() {
    let mut test = on_hard();
    assert!(test.client.visit.is_none());
    dies(&mut test);
    assert_eq!(kept(&test), DROPPED);
    assert!(test.client.inventory.items.is_empty());
}

#[test]
fn it_is_saved_with_them_before_they_wake() {
    let mut test = on_hard();
    let tick = test.world.action_clock.ticks();
    die(&mut test.client, &mut test.world, tick);
    assert_eq!(kinds_in(&test.client.inn.room), DROPPED);
    assert!(test.client.unsaved);
}

#[test]
fn dying_in_the_hall_keeps_it_too() {
    let mut test = on_hard();
    let at = Spot::middle_of((1003, 2));
    crate::hall::enter(&mut test.client, &mut test.world, at);
    dies(&mut test);
    assert_eq!(kept(&test), DROPPED);
}

#[test]
fn dying_in_the_inn_keeps_it_whichever_room_they_were_in() {
    let mut test = on_hard();
    test.send(&[ClientMessage::DevToInn]);
    let visit = test.client.visit.as_ref().expect("in the inn");
    let public = (visit.ground_site(), visit.index());
    assert!(matches!(public.0, SiteId::InnInstance(_)));
    dies(&mut test);
    assert_eq!(kept(&test), DROPPED);
    let left = test.world.site(public.0).levels.get(&public.1);
    assert!(left.is_none_or(|level| level.corpses.is_empty()));

    // Again, now in their own room: beside what is there already.
    carry_a_stone(&mut test, 2);
    dies(&mut test);
    let stones = kept(&test).into_iter().filter(|&k| k == ItemKind::Stone);
    assert_eq!(stones.count(), 2);
    assert_eq!(kinds_in(&test.client.inn.room), kept(&test), "saved");
}

#[test]
fn dying_in_a_made_area_keeps_it_too() {
    let mut test = on_hard();
    let area = DevArea {
        size: 32,
        layout: DevLayout::Moat,
        mobs: DevMobs::Kind {
            kind: shared::creature::CreatureKind::Wolf,
            count: 0,
        },
        seed: 4,
    };
    test.send(&[ClientMessage::DevGenerateArea(area)]);
    let visit = test.client.visit.as_ref().expect("in the area");
    assert!(visit.id().is_made_area());
    dies(&mut test);
    assert_eq!(kept(&test), DROPPED);
}

#[test]
fn it_lies_where_they_fell_wherever_that_lasts() {
    let mut test = on_hard();
    test.enter_a_castle();
    let visit = test.client.visit.as_ref().expect("in the castle");
    let (site, index, at) = (visit.id(), visit.index(), visit.spot());
    dies(&mut test);
    assert!(kept(&test).is_empty());
    let level = &test.world.site(site).levels[&index];
    assert_eq!(level.ground[&at].len(), DROPPED.len());
}

#[test]
fn ironman_leaves_nothing_in_a_room() {
    let mut test = on_hard();
    test.client.difficulty = Some(Difficulty::Ironman);
    let tick = test.world.action_clock.ticks();
    die(&mut test.client, &mut test.world, tick);
    assert!(kinds_in(&test.client.inn.room).is_empty());
}
