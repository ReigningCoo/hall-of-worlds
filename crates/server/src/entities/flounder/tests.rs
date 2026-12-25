//! Mobs on water a spell froze, and in it once it thaws.

use shared::creature::CreatureKind;
use shared::dungeon::Cell;
use shared::protocol::ClientMessage;

use crate::connections::tests::TestClient;
use crate::entities::Doing;
use crate::entities::tests::{beside_a_mob, run};

/// A mob of `kind` at rest in the middle of a lake, two cells of deep water
/// or more to every side, with nobody about: the cell it is on.
fn in_a_lake(kind: CreatureKind) -> (TestClient, (i64, i64)) {
    let mut test = beside_a_mob(kind, 4);
    test.send(&[ClientMessage::DevBackToStart]);
    let population = test.world.populations.0.values_mut().next().unwrap();
    let mob = &mut population.mobs[0];
    (mob.doing, mob.target) = (Doing::Idle, None);
    let at = mob.position;
    population.due.clear();
    for y in at.1 - 8..=at.1 + 8 {
        for x in at.0 - 8..=at.0 + 8 {
            let wet = (x - at.0).abs() <= 3 && (y - at.1).abs() <= 3;
            population
                .level
                .set(x, y, if wet { Cell::Water } else { Cell::Floor });
        }
    }
    (test, at)
}

#[test]
fn one_out_of_its_depth_gets_to_the_side_and_rests_there() {
    let (mut test, at) = in_a_lake(CreatureKind::Dwarf);
    let tick = test.world.action_clock.ticks();
    let population = test.world.populations.0.values_mut().next().unwrap();
    // The ice under it thaws.
    population.level.set(at.0, at.1, Cell::Ice);
    population.set_frozen(at, (Cell::Water, Cell::Water), tick);
    assert_eq!(population.level.cell(at.0, at.1), Cell::Water);
    assert_eq!(population.due.len(), 1, "a turn to come");
    run(&mut test, 400);
    let population = test.world.populations.0.values().next().unwrap();
    let (x, y) = population.mobs[0].position;
    assert_eq!(population.level.cell(x, y), Cell::Floor);
}

#[test]
fn mobs_walk_on_frozen_water_until_it_thaws() {
    let (mut test, (x, y)) = in_a_lake(CreatureKind::Dwarf);
    let place = *test.world.populations.0.keys().next().unwrap();
    let water = (x + 2, y);
    let key = (place.0, place.1, water);
    let tick = test.world.action_clock.ticks();
    (test.world.spell_marks).freeze(key, Cell::Water, tick + 10);
    let mut cells = |after: u64| {
        test.world.action_clock.advance(after);
        crate::sites::sync_spell_marks(&mut [], &mut test.world);
        let population = &test.world.populations.0[&place];
        let (x, y) = water;
        let open = population.doors.as_ref().map(|doors| doors.open.cell(x, y));
        (population.level.cell(x, y), open)
    };
    // As the way through open doors has it too, with nobody there.
    assert_eq!(cells(0), (Cell::Ice, Some(Cell::Ice)));
    assert_eq!(cells(10).0, Cell::Water, "thawed");
}

#[test]
fn a_swan_stays_on_the_water_ice_leaves() {
    let (mut test, at) = in_a_lake(CreatureKind::MuteSwan);
    let population = test.world.populations.0.values_mut().next().unwrap();
    assert!(!super::out_of_depth(&population.mobs[0], &population.level));
    population.due.insert((0, population.mobs[0].id));
    run(&mut test, 5);
    let population = test.world.populations.0.values().next().unwrap();
    assert_eq!(population.mobs[0].position, at);
}
