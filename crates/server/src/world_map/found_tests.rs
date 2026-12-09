//! Hidden pois found by walking near them on the world map.

use shared::poi::{FIND_DISTANCE, Poi};
use shared::protocol::{ClientMessage, ServerMessage};

use super::tests::{hidden_chunk, pois};
use crate::connections::tests::TestClient;

/// A client who knows of no poi but towns, standing `FIND_DISTANCE + 1`
/// points from a hidden poi, and the way one step takes them `FIND_DISTANCE`
/// from it (on land both ways).
fn beside_hidden() -> (TestClient, Poi, (i64, i64)) {
    let mut test = TestClient::new();
    test.client.reveal_pois = false;
    let poi = test.world.pois.in_chunk(hidden_chunk(&test)).unwrap();
    let far = FIND_DISTANCE + 1;
    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        let (x, y) = (poi.x + dx * far, poi.y + dy * far);
        test.send(&[ClientMessage::DevTeleport { x, y }]);
        test.steps(&[(-dx, -dy)]);
        let near = (poi.x + dx * FIND_DISTANCE, poi.y + dy * FIND_DISTANCE);
        if test.client.world_position() == near {
            test.client.character.pois.remove(&poi.chunk);
            test.send(&[ClientMessage::DevTeleport { x, y }]);
            return (test, poi, (-dx, -dy));
        }
    }
    panic!("no land either side of the poi");
}

fn known(test: &TestClient, poi: &Poi) -> bool {
    let seen = test.client.character.pois.get(&poi.chunk);
    seen.is_some_and(|seen| seen.known)
}

#[test]
fn a_hidden_poi_is_found_by_walking_within_half_its_width() {
    let (mut test, poi, step) = beside_hidden();
    assert!(!known(&test, &poi), "one point too far");
    let answers = test.steps(&[step]);
    assert!(known(&test, &poi));
    assert!(answers.contains(&ServerMessage::PoiFound { kind: poi.kind }));
    assert!(pois(&answers).iter().any(|seen| seen.chunk == poi.chunk));
    // Found once only.
    let answers = test.steps(&[(-step.0, -step.1), step]);
    assert!(!answers.contains(&ServerMessage::PoiFound { kind: poi.kind }));
}
