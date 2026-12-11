use shared::ability::Ability;
use shared::protocol::ServerMessage;

use super::*;
use crate::connections::tests::TestClient;

#[test]
fn a_toggle_behind_waiting_moves_takes_effect_at_once() {
    let mut test = TestClient::new();
    while test.end.receive().unwrap().is_some() {}
    test.client.waiting.push_back(Action::UseExit);
    assert!(use_ability(&mut test.client, Ability::Sneak, None));
    assert!(test.client.sneaking());
    assert!(matches!(
        test.end.receive().unwrap(),
        Some(ServerMessage::Sneaking(None, true))
    ));
    // The move still waits, and nothing waits behind it.
    assert_eq!(test.client.waiting.len(), 1);
    assert!(use_ability(&mut test.client, Ability::Search, None));
    assert!(test.client.searching() && !test.client.sneaking());
    assert_eq!(test.client.waiting.len(), 1);
}

#[test]
fn other_abilities_still_wait_their_turn() {
    let mut test = TestClient::new();
    test.client.waiting.push_back(Action::UseExit);
    assert!(use_ability(&mut test.client, Ability::Attack, None));
    assert!(matches!(
        test.client.waiting.back(),
        Some(Action::UseAbility {
            ability: Ability::Attack,
            ..
        })
    ));
    // Only one at a time.
    assert!(use_ability(&mut test.client, Ability::Kick, None));
    assert_eq!(test.client.waiting.len(), 2);
}
