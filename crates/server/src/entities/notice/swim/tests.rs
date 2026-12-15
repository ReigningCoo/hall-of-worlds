use shared::clearance::{Footing, swims_in};
use shared::combat::{Body, in_reach};
use shared::creature::{CreatureKind, Size};
use shared::dungeon::Cell;
use shared::facing::Heading;

use super::super::super::tests::{beside_a_mob, run};
use crate::connections::tests::TestClient;
use crate::entities::shove::knock_mob;

fn first(test: &mut TestClient) -> &mut super::super::super::Mob {
    &mut test.world.populations.0.values_mut().next().unwrap().mobs[0]
}

/// Sets `cell` on the level both the player and the mobs go by.
fn set(test: &mut TestClient, at: (i64, i64), cell: Cell) {
    test.client
        .visit
        .as_mut()
        .unwrap()
        .set_cell_for_test(at, cell);
    let population = test.world.populations.0.values_mut().next().unwrap();
    population.level.set(at.0, at.1, cell);
}

/// A `kind` in a pool of deep water 5 cells across, starting a cell in from
/// its west bank, where the player stands facing it. The player's cell.
fn in_a_pool(kind: CreatureKind) -> (TestClient, (i64, i64)) {
    let mut test = beside_a_mob(kind, 2);
    let (x, y) = test.client.visit.as_ref().unwrap().spot().cell();
    for px in x + 1..=x + 5 {
        for py in y - 2..=y + 2 {
            set(&mut test, (px, py), Cell::Water);
        }
    }
    (test, (x, y))
}

fn in_water(test: &mut TestClient) -> bool {
    let population = test.world.populations.0.values().next().unwrap();
    let (x, y) = population.mobs[0].spot.cell();
    swims_in(&population.level, x, y)
}

#[test]
fn walkers_and_flyers_are_no_swimmers() {
    // Every mob's body for reaching says so, and its mover keeps it off the
    // water.
    for kind in [CreatureKind::Wolf, CreatureKind::Pigeon] {
        let mut test = beside_a_mob(kind, 2);
        let mob = first(&mut test);
        assert!(!mob.swims(), "{kind:?}");
        assert_ne!(mob.mover().1, Footing::Aquatic);
        let body = mob.body(None);
        assert!(!body.swims && body.at == mob.spot && body.size == mob.size());
    }
}

#[test]
fn a_fish_keeps_to_the_water_fleeing() {
    let (mut test, _) = in_a_pool(CreatureKind::Fish);
    let fish = first(&mut test);
    assert!(fish.swims());
    assert_eq!(fish.mover().1, Footing::Aquatic);
    let start = fish.spot;
    let mut moved = false;
    for _ in 0..300 {
        run(&mut test, 1);
        assert!(in_water(&mut test), "{:?}", first(&mut test).spot.cell());
        moved |= first(&mut test).spot != start;
    }
    // Timid, it swam away from the player rather than staying put.
    assert!(moved);
}

#[test]
fn an_eel_bites_a_wader_but_not_someone_on_the_bank() {
    let (mut test, me) = in_a_pool(CreatureKind::Eel);
    let place = *test.world.populations.0.keys().next().unwrap();
    let reaches = |test: &TestClient| {
        let population = &test.world.populations.0[&place];
        let spot = test.client.visit.as_ref().unwrap().spot();
        let player = Body::on(population.relief(), spot, Size::Medium);
        let eel = population.mobs[0].body(population.relief());
        let level = &population.level;
        (
            in_reach(level, &eel, 0, &player),
            in_reach(level, &player, 0, &eel),
        )
    };
    first(&mut test).put((me.0 + 1, me.1));
    assert!(first(&mut test).body(None).swims);
    // On the bank: neither reaches the other.
    assert_eq!(reaches(&test), (false, false));
    // Wading in the shallows: both do.
    set(&mut test, me, Cell::Shallows);
    assert_eq!(reaches(&test), (true, true));
}

#[test]
fn a_fish_is_never_knocked_onto_land() {
    let (mut test, me) = in_a_pool(CreatureKind::Fish);
    let place = *test.world.populations.0.keys().next().unwrap();
    let id = first(&mut test).id;
    first(&mut test).put((me.0 + 1, me.1));
    // West, towards the bank and the player: never further than the water.
    knock_mob(&mut test.world, place, id, Heading::WEST, 480);
    assert_eq!(first(&mut test).spot.cell(), (me.0 + 1, me.1));
    first(&mut test).put((me.0 + 1, me.1));
    // East, along the pool: it goes.
    assert!(knock_mob(&mut test.world, place, id, Heading::EAST, 480));
    assert!(in_water(&mut test));
    assert_ne!(first(&mut test).spot.cell(), (me.0 + 1, me.1));
}
