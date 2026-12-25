//! Turning: the way faced changes at once, what is seen once a tick.

use shared::difficulty::Difficulty;
use shared::facing::Heading;
use shared::protocol::ClientMessage;

use crate::connections::tests::TestClient;

/// How many cells of their level the player remembers.
fn remembered(test: &TestClient) -> u32 {
    let visit = test.client.visit.as_ref().expect("on a level");
    let memory = &test.client.character.memory[&visit.id()][&visit.index()];
    memory.values().map(|mask| mask.count_ones()).sum()
}

fn has_turned(test: &TestClient) -> bool {
    test.client.visit.as_ref().unwrap().has_turned()
}

#[test]
fn turning_round_and_round_looks_once() {
    let mut test = TestClient::new();
    test.send(&[ClientMessage::SetDifficulty(Difficulty::Hard)]);
    test.enter_a_castle();
    let ways = [Heading::EAST, Heading::SOUTH, Heading::WEST, Heading::NORTH];
    test.send(&[ClientMessage::Face(ways[3])]);
    let before = remembered(&test);
    // However often they turn, nothing is worked out until the tick's end.
    for way in ways.into_iter().cycle().take(20) {
        test.client.face(way);
        assert_eq!(test.client.heading, way, "faced at once");
    }
    assert_eq!(remembered(&test), before);
    assert!(has_turned(&test));
    // Looking each way in turn, they see what was beside and behind them.
    for way in ways {
        test.client.face(way);
        assert!(test.client.look_round());
        assert!(!has_turned(&test));
        // Facing the same way again is no turn.
        test.client.face(way);
        assert!(!has_turned(&test));
    }
    assert!(remembered(&test) > before);
}
