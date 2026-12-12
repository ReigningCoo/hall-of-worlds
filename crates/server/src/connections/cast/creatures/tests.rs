use shared::id::Id;
use shared::protocol::CharacterId;
use shared::spell::Side;

use super::present;
use crate::connections::Client;
use crate::connections::tests::TestClient;

/// Two players in the same castle, the second as another character; the
/// first's world.
fn two_in_a_castle() -> (Vec<Client>, crate::ServerWorld) {
    let mut a = TestClient::new();
    a.enter_a_castle();
    let mut b = TestClient::new();
    b.enter_a_castle();
    b.client.character_id = Some(CharacterId(Id::for_test(77)));
    (vec![a.client, b.client], a.world)
}

/// What side the second player is on, as the first casts.
fn side_of_other(clients: &[Client], world: &crate::ServerWorld) -> Side {
    let place = clients[0].visit.as_ref().map(|visit| visit.population());
    let present = present(clients, 0, world, place).expect("the caster is here");
    let other = present.index_of(clients[1].entity_id()).expect("both here");
    present.creatures[other].side
}

#[test]
fn other_players_are_friends_only_in_the_casters_group() {
    let (mut clients, world) = two_in_a_castle();
    assert_eq!(side_of_other(&clients, &world), Side::Neutral);
    let other = clients[1].entity_id();
    clients[0].set_mates_for_test(vec![other]);
    assert_eq!(side_of_other(&clients, &world), Side::Friend);
}
