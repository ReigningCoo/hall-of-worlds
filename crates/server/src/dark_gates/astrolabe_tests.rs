//! Which gate the Astrolabe is set to, what its own player is told of it, and
//! where they step out.

use shared::dark_gate::{GateState, PlanetGates};
use shared::hall::{self, GateAddress, GatePlace};
use shared::inn::{self, spots};
use shared::protocol::{ChosenGate, ClientMessage, DevGates, GateNews, ServerMessage};
use shared::spot::Spot;
use shared::tutorial::InnQuest;
use shared::world::WorldSeed;

use super::tell::tell;
use crate::connections::tests::TestClient;

fn gate(entrance: u8) -> GatePlace {
    let address = GateAddress::for_world(WorldSeed::new(1), entrance);
    address.expect("one of the Hall's").place()
}

fn dark_and_working(test: &TestClient) -> (GatePlace, GatePlace) {
    let on = GateAddress::for_world(WorldSeed::new(1), 0).unwrap().seed();
    match test.world.dark_gates.on_planet(on) {
        PlanetGates::Dark(entrance) => (gate(entrance), gate((entrance + 1) % 8)),
        gates => panic!("{gates:?}"),
    }
}

/// What they are told their Astrolabe is set to, looking at once.
fn told(test: &mut TestClient) -> Vec<ChosenGate> {
    while test.end.receive().unwrap().is_some() {}
    test.client.endgame.look_at = 0;
    tell(&mut test.client, &test.world);
    let mut told = Vec::new();
    while let Some(message) = test.end.receive().unwrap() {
        if let ServerMessage::Gates(GateNews::Astrolabe(chosen)) = message {
            told.push(chosen);
        }
    }
    told
}

fn stand(test: &mut TestClient, (x, y): (i64, i64)) {
    test.send(&[ClientMessage::DevTeleport { x, y }]);
    let visit = test.client.visit.as_ref().expect("in the inn");
    assert_eq!(visit.position(), (x, y));
}

fn leave(test: &mut TestClient) -> (i64, i64) {
    assert!(crate::sites::leave_inn(&mut test.client));
    test.send(&[]);
    test.client.character.hall.expect("in the Hall").cell()
}

#[test]
fn the_last_gate_gone_through_is_told_and_stepped_out_opposite() {
    let mut test = TestClient::new();
    let (_, working) = dark_and_working(&test);
    let other = GatePlace::from_number(working.number() + 100);
    assert!(test.client.went_through(other.number()));
    assert!(test.client.went_through(working.number()));
    // Through one known already, it is the most recent all the same.
    assert!(test.client.went_through(other.number()));
    assert_eq!(told(&mut test), [], "only in the inn");
    test.send(&[ClientMessage::DevToInn]);
    let chosen = told(&mut test);
    let expected = ChosenGate {
        place: other.number(),
        state: GateState::Working,
        open: true,
    };
    assert!(chosen.is_empty() || chosen == [expected]);
    assert_eq!(test.client.endgame.told_astrolabe, Some(expected));
    assert_eq!(told(&mut test), [], "once");
    test.client.set_astrolabe(working);
    assert_eq!(told(&mut test)[0].place, working.number());
    assert_eq!(leave(&mut test), hall::inn_exit(working));
}

#[test]
fn a_gate_gone_dark_still_lets_them_out_opposite_it() {
    let mut test = TestClient::new();
    let (dark, _) = dark_and_working(&test);
    test.client.set_astrolabe(dark);
    test.send(&[ClientMessage::DevToInn]);
    told(&mut test);
    let chosen = test.client.endgame.told_astrolabe.unwrap();
    assert_eq!((chosen.state, chosen.open), (GateState::Dark, false));
    // It works for someone who has won, though it is still broken.
    test.send(&[ClientMessage::DevGates(DevGates::Won(true))]);
    told(&mut test);
    let chosen = test.client.endgame.told_astrolabe.unwrap();
    assert_eq!((chosen.state, chosen.open), (GateState::Dark, true));
    assert_eq!(leave(&mut test), hall::inn_exit(dark));
}

#[test]
fn seeing_a_broken_gate_in_it_sends_them_to_garrick() {
    let mut test = TestClient::new();
    let (dark, working) = dark_and_working(&test);
    test.client.set_astrolabe(working);
    test.send(&[ClientMessage::DevToInn]);
    let asks = |test: &TestClient| {
        test.client.inn.tutorial.saved.book.story == Some(InnQuest::BrokenGates)
    };
    stand(&mut test, spots::ARRIVAL);
    told(&mut test);
    assert!(!asks(&test), "a gate that works");
    test.client.set_astrolabe(dark);
    // From the far end of the main room it is out of sight.
    stand(&mut test, (spots::MIDDLE_X, spots::STAIRS.1));
    told(&mut test);
    assert!(!asks(&test), "out of sight");
    stand(&mut test, spots::ARRIVAL);
    told(&mut test);
    assert!(asks(&test));
}

#[test]
fn dying_sets_it_again() {
    let mut test = TestClient::new();
    let (dark, _) = dark_and_working(&test);
    let far = GatePlace::from_number(dark.number() + 100);
    test.client.set_astrolabe(far);
    let entrance = dark.address().entrance();
    test.client.character.world_position = test.world.gate_position(entrance).unwrap();
    crate::sites::killed(&mut test.client, &mut test.world, false);
    let now = test.client.astrolabe();
    assert_eq!(now.address().seed(), dark.address().seed());
    assert!(now != dark, "never the dark one they died at");
    test.send(&[]);
    assert_eq!(leave(&mut test), hall::inn_exit(now));
}

#[test]
fn a_new_character_never_starts_at_a_dark_gate() {
    let mut test = TestClient::new();
    assert!(crate::sites::inn::start_in_inn(
        &mut test.client,
        &test.world
    ));
    let gate = test.client.astrolabe();
    assert!(
        test.client
            .can_cross(&test.world.dark_gates, gate.address())
    );
}

#[test]
fn a_save_from_before_it_comes_out_where_it_would_have() {
    let mut test = TestClient::new();
    let gate = GatePlace::from_number(41);
    let old = hall::inn_exit(gate);
    test.client.character.inn_return = Some(Spot::middle_of(old));
    let saved = crate::storage::VisitSave {
        site: crate::storage::SiteId::Inn,
        level: inn::GROUND,
        position: Spot::middle_of(spots::START),
        from_wilderness: false,
    };
    assert!(crate::sites::resume(
        &mut test.client,
        &mut test.world,
        saved
    ));
    assert_eq!(test.client.astrolabe(), gate);
    assert_eq!(test.client.character.inn_return, None);
}
