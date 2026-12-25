use shared::dark_gate::{GateState, RELIGHT_TICKS};
use shared::protocol::{ClientMessage, DevGates, DevVitals};
use shared::spot::Spot;

use super::*;
use crate::connections::tests::TestClient;

/// A player beside their planet's dark gate, `off` its cell.
fn beside(off: (i64, i64)) -> (TestClient, GateAddress) {
    let mut test = TestClient::new();
    let first = GateAddress::for_world(test.world.seed, 0).unwrap();
    let PlanetGates::Dark(dark) = test.world.dark_gates.on_planet(first.seed()) else {
        panic!("one is dark from the start");
    };
    let point = test.world.gate_position(dark).unwrap();
    test.client.character.world_position = point;
    test.send(&[ClientMessage::Down]);
    let gate = test.world.wilderness.wild.centre_of(point.0, point.1);
    let visit = test.client.visit.as_mut().expect("in the wilderness");
    visit.move_for_test((gate.0 + off.0, gate.1 + off.1));
    let address = GateAddress::for_world(test.world.seed, dark).unwrap();
    (test, address)
}

fn is_dark(test: &TestClient, gate: GateAddress) -> bool {
    test.world.dark_gates.state(gate) == GateState::Dark
}

fn told(answers: &[ServerMessage]) -> Vec<RelightNews> {
    let news = answers.iter().filter_map(|answer| match answer {
        ServerMessage::Gates(GateNews::Relight(news)) => Some(*news),
        _ => None,
    });
    news.collect()
}

const TICKS: u32 = RELIGHT_TICKS as u32;

#[test]
fn a_gate_is_relit_after_ten_seconds_beside_it() {
    let (mut test, gate) = beside((1, 1));
    let answers = test.send(&[ClientMessage::Relight]);
    assert_eq!(told(&answers), [RelightNews::Started { ticks: TICKS }]);
    let begun = test.client.fight.begins(Spot::default());
    assert_eq!(begun, None, "no mob hears it");
    test.land_for(RELIGHT_TICKS - 1);
    assert!(is_dark(&test, gate));
    test.land_for(1);
    assert!(!is_dark(&test, gate));
    assert_eq!(told(&test.send(&[])), [RelightNews::Done]);
}

#[test]
fn it_is_not_begun_from_further_off_or_at_a_gate_that_is_not_dark() {
    let (mut test, gate) = beside((2, 0));
    let answers = test.send(&[ClientMessage::Relight]);
    assert_eq!(told(&answers), [RelightNews::NotDark]);
    let (mut lit, _) = beside((1, 0));
    lit.send(&[ClientMessage::DevGates(DevGates::Relight)]);
    let answers = lit.send(&[ClientMessage::Relight]);
    assert_eq!(told(&answers), [RelightNews::NotDark]);
    assert!(is_dark(&test, gate));
}

#[test]
fn being_hurt_calling_it_off_or_leaving_stops_it() {
    let hurt = ClientMessage::DevVitals(DevVitals::Hurt(1));
    for stop in [hurt, ClientMessage::CancelAbility] {
        let (mut test, gate) = beside((1, 0));
        test.send(&[ClientMessage::Relight]);
        test.land_for(RELIGHT_TICKS / 2);
        let answers = test.send(&[stop]);
        assert_eq!(told(&answers), [RelightNews::Stopped]);
        let over = ServerMessage::Busy(None, Busy::Relight, 0);
        assert!(answers.contains(&over), "the pose ends too");
        test.land_for(RELIGHT_TICKS);
        assert!(is_dark(&test, gate));
    }
    let (mut test, gate) = beside((1, 0));
    test.send(&[ClientMessage::Relight]);
    test.send(&[ClientMessage::Up]);
    test.land_for(RELIGHT_TICKS + 1);
    assert!(is_dark(&test, gate), "left part way");
    let (mut test, gate) = beside((1, 0));
    test.send(&[ClientMessage::Relight]);
    let world = test.leave();
    assert_eq!(world.dark_gates.state(gate), GateState::Dark);
}

#[test]
fn of_two_at_it_the_second_is_told_and_nothing_changes() {
    let (mut test, gate) = beside((1, 0));
    test.send(&[ClientMessage::Relight]);
    test.land_for(RELIGHT_TICKS - 1);
    assert!(test.world.dark_gates.relight(gate));
    let before = test.world.dark_gates.last_relit(gate.seed());
    test.land_for(1);
    assert_eq!(told(&test.send(&[])), [RelightNews::NotDark]);
    assert_eq!(test.world.dark_gates.last_relit(gate.seed()), before);
}
