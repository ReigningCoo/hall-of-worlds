//! Seeing a dark gate, by the server's own sight, begins the quest to ask
//! Garrick about them; nothing else about a gate does.

use shared::dark_gate::{GateState, PlanetGates};
use shared::difficulty::Difficulty;
use shared::facing::Heading;
use shared::hall::{GateAddress, HALL_LENGTH};
use shared::protocol::{BrokenGate, ClientMessage, DevGates};
use shared::spot::Spot;
use shared::tutorial::InnQuest;
use shared::world::WorldSeed;

use super::seen::sees_dark;
use super::tell::{broken_near, tell};
use crate::connections::tests::TestClient;

fn dark(test: &TestClient) -> GateAddress {
    let gate = |entrance| GateAddress::for_world(WorldSeed::new(1), entrance).unwrap();
    match test.world.dark_gates.on_planet(gate(0).seed()) {
        PlanetGates::Dark(entrance) => gate(entrance),
        gates => panic!("{gates:?}"),
    }
}

fn broken(gate: GateAddress, state: GateState, open: bool) -> BrokenGate {
    let place = gate.place().number();
    BrokenGate { place, state, open }
}

/// Whether they see `gate`, the only broken one.
fn sees(test: &mut TestClient, gate: BrokenGate) -> bool {
    sees_dark(&mut test.client, &test.world, &[gate])
}

/// In the Hall, `along` tiles from before `gate`, facing `heading`.
fn in_hall(test: &mut TestClient, gate: GateAddress, along: i64, heading: Heading) {
    let (x, y) = gate.place().front();
    let at = Spot::middle_of((x + along, y));
    crate::hall::enter(&mut test.client, &mut test.world, at);
    test.client.heading = heading;
}

/// The heading to a gate from before it.
fn facing(gate: GateAddress) -> Heading {
    match gate.place().y() < 0 {
        true => Heading::NORTH,
        false => Heading::SOUTH,
    }
}

#[test]
fn in_the_hall_a_dark_gate_ahead_and_near_is_seen() {
    let mut test = TestClient::new();
    // Easy and Normal see all round.
    test.send(&[ClientMessage::SetDifficulty(Difficulty::Hard)]);
    let gate = dark(&test);
    let shut = broken(gate, GateState::Dark, false);
    in_hall(&mut test, gate, 0, facing(gate));
    assert!(sees(&mut test, shut));
    // Told of 100 tiles each way, but not behind their back or far along.
    in_hall(&mut test, gate, -10, Heading::WEST);
    assert!(!sees(&mut test, shut));
    in_hall(&mut test, gate, -10, Heading::EAST);
    assert!(sees(&mut test, shut));
    in_hall(&mut test, gate, -30, Heading::EAST);
    assert!(!sees(&mut test, shut));
    // However many times round the Hall they have been.
    let (x, y) = gate.place().front();
    test.client.character.hall = Some(Spot::middle_of((x + HALL_LENGTH, y)));
    test.client.heading = facing(gate);
    assert!(sees(&mut test, shut));
}

#[test]
fn a_recovering_gate_or_one_open_to_them_is_not_seen_as_dark() {
    let mut test = TestClient::new();
    let gate = dark(&test);
    in_hall(&mut test, gate, 0, facing(gate));
    assert!(!sees(&mut test, broken(gate, GateState::Dark, true)));
    assert!(test.world.dark_gates.relight(gate));
    let state = test.world.dark_gates.state(gate);
    assert!(matches!(state, GateState::Recovering { .. }), "{state:?}");
    assert!(!sees(&mut test, broken(gate, state, true)));
}

#[test]
fn on_the_world_map_it_is_seen_from_close_by() {
    let mut test = TestClient::new();
    let gate = dark(&test);
    let (x, y) = test.world.gate_position(gate.entrance()).unwrap();
    test.client.character.world_position = (x + 200, y);
    assert_eq!(broken_near(&test.client, &test.world).len(), 1);
    assert!(!sees(&mut test, broken(gate, GateState::Dark, false)));
    test.client.character.world_position = (x + 20, y);
    assert!(sees(&mut test, broken(gate, GateState::Dark, false)));
}

#[test]
fn in_the_wilderness_it_is_seen_as_a_cell_in_sight() {
    let mut test = TestClient::new();
    test.send(&[ClientMessage::SetDifficulty(Difficulty::Hard)]);
    let gate = dark(&test);
    let shut = broken(gate, GateState::Dark, false);
    test.client.character.world_position = test.world.gate_position(gate.entrance()).unwrap();
    test.send(&[ClientMessage::Down]);
    let (x, y) = test.world.gate_position(gate.entrance()).unwrap();
    let (x, y) = test.world.wilderness.wild.centre_of(x, y);
    // From whichever side has nothing in the way (nearer than this, they
    // know what is behind them).
    let ways = [
        (-8, 0, Heading::EAST),
        (8, 0, Heading::WEST),
        (0, -8, Heading::SOUTH),
        (0, 8, Heading::NORTH),
    ];
    let clear = ways.into_iter().find(|&(dx, dy, heading)| {
        let (x, y) = (x + dx, y + dy);
        test.send(&[ClientMessage::DevTeleport { x, y }]);
        test.send(&[ClientMessage::Face(heading)]);
        let visit = test.client.visit.as_ref().expect("in the wilderness");
        visit.is_wilderness() && visit.position() == (x, y) && sees(&mut test, shut)
    });
    let (.., heading) = clear.expect("seen from some side");
    test.send(&[ClientMessage::Face(heading.turned(1 << 15))]);
    assert!(!sees(&mut test, shut));
    // Nor under a roof, whatever is outside.
    test.enter_a_castle();
    assert!(!sees(&mut test, shut));
}

#[test]
fn the_first_sight_begins_the_quest_and_winning_first_never_does() {
    let mut test = TestClient::new();
    let gate = dark(&test);
    test.client.character.world_position = test.world.gate_position(gate.entrance()).unwrap();
    test.send(&[ClientMessage::DevGates(DevGates::Won(true))]);
    let story = |test: &TestClient| test.client.inn.tutorial.saved.book.story;
    test.client.endgame.look_at = 0;
    tell(&mut test.client, &test.world);
    assert_eq!(story(&test), None);
    test.send(&[ClientMessage::DevGates(DevGates::Won(false))]);
    test.client.endgame.look_at = 0;
    tell(&mut test.client, &test.world);
    assert_eq!(story(&test), Some(InnQuest::BrokenGates));
}
