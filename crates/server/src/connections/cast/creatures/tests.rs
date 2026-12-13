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
    let caster = super::Caster::of_player(clients, 0);
    let present = present(clients, &caster, world, place).expect("the caster is here");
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

#[test]
fn a_goblin_casting_sees_itself_first_and_the_player_as_its_enemy() {
    let mut test = TestClient::new();
    test.enter_a_castle();
    let (x, y) = test.client.visit.as_ref().unwrap().room_to_walk_east(1);
    test.send(&[shared::protocol::ClientMessage::DevTeleport { x, y }]);
    let place = test.client.visit.as_ref().unwrap().population();
    let population = test.world.populations.0.get_mut(&place).unwrap();
    let kind = shared::creature::CreatureKind::Goblin;
    let goblin = population.remake_for_test(0, kind, (x + 1, y)).id;
    let skills = shared::skill::Skills::default();
    let caster = super::Caster::of_mob((&test.world, test.client.world), place, goblin, &skills)
        .expect("the goblin is there");
    let clients = std::slice::from_ref(&test.client);
    let present = present(clients, &caster, &test.world, Some(place)).expect("both here");
    assert_eq!(present.ids[0], goblin);
    assert_eq!(present.creatures[0].side, Side::Caster);
    let me = present.index_of(test.client.entity_id()).unwrap();
    assert_eq!(present.creatures[me].side, Side::Enemy);
}
