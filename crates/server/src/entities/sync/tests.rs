use shared::id::Id;
use shared::protocol::CharacterId;

use super::*;
use crate::connections::tests::TestClient;

#[test]
fn a_place_is_counted_the_near_way_round_the_planet() {
    assert_eq!(near_side((2, 5), (998, 7), 1_000), (-2, 7));
    assert_eq!(near_side((998, 7), (2, 5), 1_000), (1_002, 5));
    assert_eq!(near_side((400, 0), (420, 0), 1_000), (420, 0));
    // Whichever way round either has walked.
    assert_eq!(near_side((-3, 0), (1_004, 0), 1_000), (4, 0));
    assert_eq!(near_side((2_001, 0), (999, 0), 1_000), (1_999, 0));
}

#[test]
fn players_either_side_of_the_seam_are_told_of_each_other_beside_them() {
    let first = TestClient::new();
    let mut world = first.world;
    let second = TestClient::new();
    let mut clients = [first.client, second.client];
    clients[1].character_id = Some(CharacterId(Id::for_test(1001)));
    let (width, y) = (world.width, clients[0].character.world_position.1);
    clients[0].character.world_position = (2, y);
    clients[1].character.world_position = (width - 2, y);
    let ends = [first.end, second.end];
    sync(&mut clients, &mut world, &[]);
    let told = ends.each_ref().map(|end| {
        let answers = std::iter::from_fn(|| end.receive().unwrap());
        let mut seen = answers.filter_map(|answer| match answer {
            ServerMessage::EntitySeen(look) => Some((look.x, look.y)),
            _ => None,
        });
        seen.next()
    });
    assert_eq!(told, [Some((-2, y)), Some((width + 2, y))]);
}
