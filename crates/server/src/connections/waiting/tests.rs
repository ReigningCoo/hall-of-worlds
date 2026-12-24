//! What a client asks for while it owes time waits its turn, but only so much
//! of it.

use shared::protocol::{ClientMessage, DoorAsk, QuestAsk, ServerMessage};

use crate::connections::tests::TestClient;
use crate::ids::new_id;

/// More of anything than may wait.
const MANY: usize = 300;

/// A player owing far more time than passes in the test.
fn owing() -> TestClient {
    let mut test = TestClient::new();
    test.time_passes = false;
    test.client.energy.spend(0, 210, 1_000_000);
    test
}

#[test]
fn only_so_much_of_any_kind_waits() {
    let town = shared::poi::ChunkPos { x: 0, y: 0 };
    let asks = [
        ClientMessage::UseExit,
        ClientMessage::Door(DoorAsk::CloseNear),
        ClientMessage::Quest(QuestAsk::Markers { town }),
        ClientMessage::DropItem { item: new_id() },
    ];
    for ask in asks {
        let mut test = owing();
        test.send_exact(&vec![ask.clone(); MANY]);
        let waiting = test.client.waiting.len();
        assert!((64..MANY / 2).contains(&waiting), "{waiting} of {ask:?}");
    }
}

#[test]
fn a_thing_that_cant_wait_is_put_right() {
    let mut test = owing();
    test.send_exact(&vec![ClientMessage::UseExit; MANY]);
    let told = test.send_exact(&[ClientMessage::DropItem { item: new_id() }]);
    assert!(
        told.iter()
            .any(|told| matches!(told, ServerMessage::Inventory(_)))
    );
}
