use shared::protocol::ClientMessage;
use shared::spell::{TELEPORTING, lasting};
use shared::spot::Spot;
use shared::trap::Setter;

use super::super::came_into;
use super::super::play_tests::{Cave, cave, set, snare, snared, trap};

/// A cave with nobody in the way, the player in a cell with two free ones east
/// of it: the player's.
fn corridor() -> (Cave, (i64, i64)) {
    let mut cave = cave();
    for population in cave.test.world.populations.0.values_mut() {
        population.mobs.clear();
    }
    let visit = cave.test.client.visit.as_mut().unwrap();
    let at = visit.room_to_walk_east(2);
    visit.move_for_test(at);
    (cave, at)
}

fn position(cave: &Cave) -> (i64, i64) {
    cave.test.client.visit.as_ref().unwrap().position()
}

#[test]
fn a_snare_crossed_in_one_move_stops_the_walk_there() {
    let (mut cave, (x, y)) = corridor();
    let snare = snare((x + 1, y), Setter::Site);
    let id = snare.id;
    set(&mut cave.test, snare);
    cave.test.move_to(Spot::middle_of((x + 2, y)));
    assert_eq!(position(&cave), (x + 1, y));
    assert!(snared(&cave.test));
    assert!(trap(&mut cave.test, id).spent);
}

#[test]
fn a_known_snare_crossed_in_one_move_is_passed() {
    let (mut cave, (x, y)) = corridor();
    let mut known = snare((x + 1, y), Setter::Site);
    known.hidden = false;
    set(&mut cave.test, known);
    cave.test.move_to(Spot::middle_of((x + 2, y)));
    assert_eq!(position(&cave), (x + 2, y));
    assert!(!snared(&cave.test));
}

#[test]
fn a_teleport_onto_a_snare_sets_it_off() {
    let (mut cave, (x, y)) = corridor();
    // Going there and back shows the client the cell first.
    cave.test.move_to(Spot::middle_of((x + 1, y)));
    cave.test.move_to(Spot::middle_of((x, y)));
    set(&mut cave.test, snare((x + 1, y), Setter::Site));
    let tick = cave.test.world.action_clock.ticks();
    let teleport = lasting(TELEPORTING, 1, None, tick).unwrap();
    cave.test.client.sheet.effects.add(teleport);
    let to = Spot::middle_of((x + 1, y));
    let map = cave.test.client.map;
    let number = 100;
    cave.test
        .send(&[ClientMessage::Teleport { map, number, to }]);
    assert_eq!(position(&cave), (x + 1, y));
    assert!(snared(&cave.test));
}

#[test]
fn someone_knocked_onto_a_snare_sets_it_off() {
    let (mut cave, at) = corridor();
    set(&mut cave.test, snare(at, Setter::Site));
    let clients = std::slice::from_mut(&mut cave.test.client);
    came_into(clients, 0, &mut cave.test.world);
    assert!(snared(&cave.test));
}
