//! What happens at a place's cells reaches the mobs of the live area it is
//! set into, and what the wilderness's own mobs were made with falls.

use shared::door::{Side, Swing};
use shared::dungeon::Cell;
use shared::protocol::ClientMessage;
use shared::tree::TreeStage;
use shared::wilderness::BLOCK_SIZE;

use super::*;
use crate::connections::tests::TestClient;
use crate::entities::Population;
use crate::sites::{DoorChange, TreeChange, TreeNews, share_doors, share_trees};

fn population(test: &TestClient) -> &Population {
    let visit = test.client.visit.as_ref().expect("in the wilderness");
    &test.world.populations.0[&visit.population()]
}

/// Every cell of the live area's level.
fn cells(test: &TestClient) -> impl Iterator<Item = (i64, i64)> + use<> {
    let (min_x, min_y, width, height) = population(test).level().bounds();
    let rows = min_y..min_y + height;
    rows.flat_map(move |y| (min_x..min_x + width).map(move |x| (x, y)))
}

#[test]
fn mobs_in_the_wilderness_know_a_door_is_opened_and_closed() {
    let (mut test, _) = at_a_farm();
    let (x, y) = cells(&test)
        .find(|&(x, y)| population(&test).level().is_shut(x, y))
        .expect("a farm has a shut door");
    let visit = test.client.visit.as_ref().unwrap();
    let (key, mut door) = visit.door_for_test((x, y)).expect("a door there");
    for (swing, shut) in [(Swing::Open(Side::North), false), (Swing::Closed, true)] {
        door.swing = swing;
        test.world.door_changes.push(DoorChange { key, door });
        share_doors(std::slice::from_mut(&mut test.client), &mut test.world);
        assert_eq!(population(&test).level().is_shut(x, y), shut);
    }
}

#[test]
fn mobs_in_the_wilderness_know_a_tree_is_felled() {
    let (mut test, _) = at_a_farm();
    let level = population(&test).level();
    let (x, y) = cells(&test)
        .find(|&(x, y)| level.cell(x, y) == Cell::Tree && level.felled_at(x, y).is_none())
        .expect("a tree near a farm");
    let visit = test.client.visit.as_ref().unwrap();
    let key = visit.plant_key(x, y);
    let news = TreeNews::Stage(TreeStage::Stump);
    test.world.tree_changes.push(TreeChange { key, news });
    share_trees(std::slice::from_mut(&mut test.client), &mut test.world);
    let felled = population(&test).level().felled_at(x, y);
    assert_eq!(felled, Some(TreeStage::Stump));
}

#[test]
fn what_a_wild_mob_was_made_with_falls_when_it_dies() {
    let mut test = TestClient::of(ServerWorld::new(shared::world::WorldSeed::new(12345)));
    test.send(&[ClientMessage::Down]);
    let from = test.client.visit.as_ref().unwrap().position();
    // Walk until there is someone of the wilderness's own with a weapon.
    let armed = (0..60).find_map(|n| {
        let visit = test.client.visit.as_mut().unwrap();
        visit.move_for_test((from.0 + n * 5 * BLOCK_SIZE, from.1));
        keep_wild_areas(std::slice::from_mut(&mut test.client), &mut test.world);
        let mobs = &population(&test).mobs;
        let gear = &test.world.wilderness.areas.gear;
        let armed = |mob: &&Mob| gear.get(&mob.id).is_some_and(|gear| !gear.items.is_empty());
        mobs.iter().find(armed).map(|mob| (mob.id, mob.position))
    });
    let (id, at) = armed.expect("someone armed within 300 blocks");
    let place = test.client.visit.as_ref().unwrap().population();
    super::super::gear::bury(&mut test.world, place, 0, id, true);
    let wild = &test.world.site(SiteId::Wilderness).levels[&0];
    let fallen = wild.ground.iter().filter(|(spot, _)| spot.cell() == at);
    let fallen: usize = fallen.map(|(_, items)| items.len()).sum();
    assert!(fallen > 0, "its weapon falls where it stood");
    assert!(!wild.records.contains_key(&id), "nothing of it is kept");
}
