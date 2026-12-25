//! Players near each other in the wilderness: the same creatures round them,
//! wherever each came down and wherever they walk.

use std::collections::BTreeSet;

use shared::id::Id;
use shared::protocol::ClientMessage;
use shared::wilderness::{BLOCK_SIZE, BlockPos};

use super::*;
use crate::connections::tests::TestClient;

/// Two players come down at the same place in the wilderness, the areas not
/// worked out yet.
pub(super) fn two_down() -> (Vec<Client>, ServerWorld) {
    down(2)
}

/// This many players down at the same place.
fn down(players: usize) -> (Vec<Client>, ServerWorld) {
    let mut world = crate::ServerWorld::new(shared::world::WorldSeed::new(12345));
    let mut clients = Vec::new();
    for _ in 0..players {
        let mut test = TestClient::of(world);
        test.send(&[ClientMessage::Down]);
        clients.push(test.client);
        world = test.world;
    }
    (clients, world)
}

/// Puts a player `blocks` east of where the first came down.
pub(super) fn put(client: &mut Client, from: (i64, i64), blocks: i64) {
    let visit = client.visit.as_mut().expect("in the wilderness");
    visit.move_for_test((from.0 + blocks * BLOCK_SIZE, from.1));
}

pub(super) fn at(client: &Client) -> (i64, i64) {
    client.visit.as_ref().expect("in the wilderness").position()
}

pub(super) fn area(client: &Client) -> u32 {
    client.visit.as_ref().unwrap().wild_area()
}

/// Every block round each player is their own area's, and so is every mob
/// standing in one.
fn all_held(clients: &[Client], world: &ServerWorld) {
    let wild = &world.wilderness.wild;
    for client in clients {
        let (x, y) = at(client);
        let block = wild.block_of(x, y);
        for (dx, dy) in (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (dx, dy))) {
            let near = BlockPos {
                x: block.x + dx,
                y: block.y + dy,
            };
            let owner = world.wilderness.areas.owner.get(&near);
            assert_eq!(owner, Some(&area(client)), "{near:?} round {block:?}");
        }
        for (at, population) in &world.populations.0 {
            if at.0 != SiteId::Wilderness || *at == place(area(client)) {
                continue;
            }
            for mob in &population.mobs {
                let theirs = wild.block_of(mob.position.0, mob.position.1);
                let apart = (theirs.x - block.x).abs().max((theirs.y - block.y).abs());
                assert!(apart > 1, "one beside {block:?} is in another's area");
            }
        }
    }
}

/// The ids of every mob about in the wilderness, each once.
fn about(world: &ServerWorld) -> BTreeSet<Id> {
    let mut ids = BTreeSet::new();
    for (_, population) in (world.populations.0.iter()).filter(|(p, _)| p.0 == SiteId::Wilderness) {
        for mob in &population.mobs {
            assert!(ids.insert(mob.id), "in one area only");
        }
    }
    ids
}

#[test]
fn players_who_come_down_near_each_other_share_the_creatures_there() {
    for blocks in 1..=4 {
        let (mut clients, mut world) = two_down();
        let from = at(&clients[0]);
        put(&mut clients[1], from, blocks);
        // One, then the other.
        keep_wild_areas(&mut clients[..1], &mut world);
        keep_wild_areas(&mut clients, &mut world);
        assert_eq!(area(&clients[0]), area(&clients[1]), "{blocks} blocks");
        all_held(&clients, &world);
    }
}

/// Three spread wider than one area can be: each has every creature round
/// them, whoever walks in between, and none of the creatures is lost.
#[test]
fn three_spread_wide_each_have_the_creatures_round_them() {
    let (mut clients, mut world) = down(3);
    let from = at(&clients[0]);
    let mut before = BTreeSet::new();
    for (second, third) in [
        (0, 0),
        (3, 5),
        (3, 6),
        (2, 6),
        (4, 6),
        (4, 7),
        (3, 6),
        (3, 5),
    ] {
        put(&mut clients[1], from, second);
        put(&mut clients[2], from, third);
        keep_wild_areas(&mut clients, &mut world);
        all_held(&clients, &world);
        let now = about(&world);
        let kept = world.wilderness.areas.kept.values();
        let resting: BTreeSet<Id> = kept.flat_map(|(mobs, _)| mobs).map(|mob| mob.id).collect();
        for id in before {
            assert!(now.contains(&id) || resting.contains(&id), "one vanished");
        }
        before = now;
    }
}

#[test]
fn creatures_stay_as_two_players_walk_on_together() {
    let (mut clients, mut world) = two_down();
    let from = at(&clients[0]);
    keep_wild_areas(&mut clients, &mut world);
    for blocks in 1..=8 {
        // The first a tick ahead of the second.
        for n in 0..2 {
            let here = at(&clients[n]);
            let wild = &world.wilderness.wild;
            let (x, y) = (wild.block_of(here.0, here.1).x, here.1);
            // Those they could have in sight before the step and after it.
            let near = |mob: &Mob| {
                let gone = wild.block_of(mob.position.0, mob.position.1).x - x;
                (0..=1).contains(&gone) && (mob.position.1 - y).abs() <= BLOCK_SIZE
            };
            let population = &world.populations.0[&place(area(&clients[n]))];
            let before: Vec<Id> = (population.mobs.iter())
                .filter(|m| near(m))
                .map(|m| m.id)
                .collect();
            put(&mut clients[n], from, blocks);
            keep_wild_areas(&mut clients, &mut world);
            all_held(&clients, &world);
            let population = &world.populations.0[&place(area(&clients[n]))];
            for id in before {
                let still = population.mobs.iter().any(|mob| mob.id == id);
                assert!(still, "one vanished {blocks} blocks along");
            }
        }
    }
}

#[test]
fn players_who_part_have_an_area_each_and_meet_again_in_one() {
    let (mut clients, mut world) = two_down();
    let from = at(&clients[0]);
    keep_wild_areas(&mut clients, &mut world);
    let shared = area(&clients[0]);
    for blocks in 1..=10 {
        put(&mut clients[1], from, blocks);
        keep_wild_areas(&mut clients, &mut world);
        all_held(&clients, &world);
        about(&world);
    }
    assert_ne!(area(&clients[0]), area(&clients[1]));
    assert!(clients.iter().any(|client| area(client) == shared));
    assert_eq!(world.wilderness.areas.areas.len(), 2);
    for blocks in (0..10).rev() {
        let before = about(&world);
        put(&mut clients[1], from, blocks);
        keep_wild_areas(&mut clients, &mut world);
        all_held(&clients, &world);
        let kept = world.wilderness.areas.kept.values();
        let resting: BTreeSet<Id> = kept.flat_map(|(mobs, _)| mobs).map(|mob| mob.id).collect();
        let now = about(&world);
        for id in before {
            assert!(now.contains(&id) || resting.contains(&id), "one vanished");
        }
    }
    assert_eq!(area(&clients[0]), area(&clients[1]));
    assert_eq!(world.wilderness.areas.areas.len(), 1);
}
