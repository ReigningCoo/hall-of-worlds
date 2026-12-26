//! Choosing on the Astrolabe at its panel, and that no address ever shuts
//! anyone in the inn.

use shared::astrolabe::{AstrolabeAsk, turned};
use shared::dark_gate::PlanetGates;
use shared::hall::{self, GateCode, GatePlace, RUNES};
use shared::inn::spots;
use shared::protocol::{ClientMessage, DoorAsk, GateNews, ServerMessage};
use shared::rune::teach;
use shared::tutorial::InnQuest;

use super::tell::tell;
use crate::connections::tests::TestClient;

/// At the Astrolabe, set to `gate`.
fn at_it(gate: GatePlace) -> TestClient {
    let mut test = TestClient::new();
    test.client.set_astrolabe(gate);
    test.send(&[ClientMessage::DevToInn]);
    stand(&mut test, spots::ARRIVAL);
    test
}

fn stand(test: &mut TestClient, (x, y): (i64, i64)) {
    test.send(&[ClientMessage::DevTeleport { x, y }]);
}

fn ask(test: &mut TestClient, ask: AstrolabeAsk) -> Vec<GateNews> {
    gate_news(test.send(&[ClientMessage::Astrolabe(ask)]))
}

fn gate_news(messages: Vec<ServerMessage>) -> Vec<GateNews> {
    let news = messages.into_iter().filter_map(|message| match message {
        ServerMessage::Gates(news) => Some(news),
        _ => None,
    });
    news.collect()
}

/// Knowing every rune, an ask that leaves `code` no gate's.
fn to_nowhere(test: &mut TestClient, code: GateCode) -> (AstrolabeAsk, GateCode) {
    (0..RUNES.len() as u8).for_each(|rune| teach(&mut test.client.sheet.skills, rune));
    let changed = (0..RUNES.len() as u8).map(|rune| {
        let mut changed = code;
        changed.0[0] = rune;
        changed
    });
    let nowhere = (changed.into_iter().find(|code| code.place().is_none())).expect("most are");
    let ask = AstrolabeAsk::Rune {
        at: 0,
        from: code.0[0],
        to: nowhere.0[0],
    };
    (ask, nowhere)
}

const ON: AstrolabeAsk = AstrolabeAsk::Turn { forward: true };

fn some_gate() -> GatePlace {
    GatePlace::from_number(1_234_567)
}

#[test]
fn a_hand_turns_to_the_next_gate_even_one_never_visited() {
    let gate = some_gate();
    let mut test = at_it(gate);
    assert_eq!(ask(&mut test, ON), []);
    assert_eq!(test.client.astrolabe(), turned(gate, true));
    assert!(test.client.unsaved);
    ask(&mut test, AstrolabeAsk::Turn { forward: false });
    assert_eq!(test.client.astrolabe(), gate);
}

#[test]
fn nothing_is_chosen_from_away_from_it() {
    let gate = some_gate();
    let mut test = at_it(gate);
    stand(&mut test, spots::START);
    assert_eq!(ask(&mut test, ON), [GateNews::Unmoved]);
    let mut outside = TestClient::new();
    outside.client.set_astrolabe(gate);
    assert_eq!(ask(&mut outside, ON), [GateNews::Unmoved]);
    assert_eq!(outside.client.astrolabe(), gate);
    assert_eq!(test.client.astrolabe(), gate);
}

#[test]
fn the_window_goes_only_to_planets_visited() {
    let gate = some_gate();
    let mut test = at_it(gate);
    let other = GatePlace::from_number(gate.number() + 1_000);
    let seed = other.address().seed();
    let planet = AstrolabeAsk::Planet { seed };
    assert_eq!(ask(&mut test, planet), [GateNews::Unmoved]);
    test.client.went_through(other.number());
    test.client.set_astrolabe(gate);
    assert_eq!(ask(&mut test, planet), []);
    let now = test.client.astrolabe().address();
    assert_eq!((now.seed(), now.entrance()), (seed, 0));
    let none = AstrolabeAsk::Planet { seed: u32::MAX };
    assert_eq!(ask(&mut test, none), [GateNews::Unmoved]);
}

#[test]
fn a_rune_needs_both_known() {
    let gate = some_gate();
    let mut test = at_it(gate);
    let from = gate.code().0[0];
    let change = AstrolabeAsk::Rune {
        at: 0,
        from,
        to: (from + 1) % 32,
    };
    assert_eq!(ask(&mut test, change), [GateNews::Unmoved]);
    teach(&mut test.client.sheet.skills, from);
    assert_eq!(ask(&mut test, change), [GateNews::Unmoved]);
    assert_eq!(test.client.astrolabe(), gate);
    let (change, code) = to_nowhere(&mut test, gate.code());
    assert_eq!(ask(&mut test, change), [GateNews::NoGate(code)]);
    // And back again by the same rune.
    let back = AstrolabeAsk::Rune {
        at: 0,
        from: code.0[0],
        to: from,
    };
    ask(&mut test, back);
    assert_eq!(test.client.endgame.nowhere, None);
    assert_eq!(test.client.astrolabe(), gate);
}

/// What ends an address that leads nowhere.
fn ended_by(end: impl FnOnce(&mut TestClient)) {
    let gate = some_gate();
    let mut test = at_it(gate);
    let (change, code) = to_nowhere(&mut test, gate.code());
    ask(&mut test, change);
    assert_eq!(test.client.endgame.nowhere, Some(code));
    // Never what is saved.
    assert_eq!(test.client.endgame.saved.astrolabe, Some(gate.number()));
    tell(&mut test.client, &test.world);
    assert_eq!(test.client.endgame.nowhere, Some(code), "while at it");
    end(&mut test);
    tell(&mut test.client, &test.world);
    assert_eq!(test.client.endgame.nowhere, None);
    assert_eq!(test.client.astrolabe(), gate);
}

#[test]
fn an_address_that_is_no_gates_is_put_back_however_they_leave_it() {
    ended_by(|test| {
        ask(test, AstrolabeAsk::Close);
        tell(&mut test.client, &test.world);
        let news = gate_news(test.send(&[]));
        let told = |news: &GateNews| matches!(news, GateNews::Astrolabe(_));
        assert!(news.iter().any(told), "told the gate again: {news:?}");
    });
    ended_by(|test| stand(test, spots::START));
    ended_by(|test| {
        // Joining again.
        test.client.send_endgame();
    });
    ended_by(|test| {
        test.client.went_through(some_gate().number());
    });
    ended_by(|test| {
        crate::sites::killed(&mut test.client, &mut test.world, false);
        test.send(&[]);
    });
}

#[test]
fn the_door_is_shut_once_and_never_twice() {
    let gate = some_gate();
    let mut test = at_it(gate);
    let (change, _) = to_nowhere(&mut test, gate.code());
    ask(&mut test, change);
    let (x, y) = spots::ENTRANCE;
    test.send(&[ClientMessage::Door(DoorAsk::Open { x, y })]);
    let news = gate_news(test.steps(&[(0, 1)]));
    assert!(news.contains(&GateNews::ShutIn), "{news:?}");
    assert!(crate::sites::in_inn(&test.client));
    // Back in and out again.
    test.steps(&[(0, -1), (0, 1)]);
    let hall = test.client.character.hall.expect("out in the Hall");
    assert_eq!(hall.cell(), hall::inn_exit(gate));
}

#[test]
fn choosing_a_broken_gate_sends_them_to_garrick_and_lets_them_out() {
    let mut test = at_it(some_gate());
    let on = hall::GateAddress::for_world(shared::world::WorldSeed::new(1), 0).unwrap();
    let PlanetGates::Dark(entrance) = test.world.dark_gates.on_planet(on.seed()) else {
        panic!("one is dark at first");
    };
    let dark = hall::GateAddress::new(on.seed(), entrance).unwrap().place();
    test.client.set_astrolabe(turned(dark, false));
    test.client.heading = shared::facing::Heading::WEST;
    ask(&mut test, ON);
    assert_eq!(test.client.astrolabe(), dark);
    let story = test.client.inn.tutorial.saved.book.story;
    assert_eq!(story, Some(InnQuest::BrokenGates));
    assert!(crate::sites::leave_inn(&mut test.client));
    test.send(&[]);
    let hall = test.client.character.hall.expect("out in the Hall");
    assert_eq!(hall.cell(), hall::inn_exit(dark));
}
