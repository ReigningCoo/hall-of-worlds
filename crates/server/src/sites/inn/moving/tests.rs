use shared::id::Id;
use shared::protocol::{CharacterId, ClientMessage, local_pair};
use std::collections::BTreeMap;

use super::{MOST_IN_ONE, choose, instance_for};
use crate::connections::Client;
use crate::connections::tests::TestClient;
use crate::storage::SiteId;

fn counts(pairs: &[(u32, usize)]) -> BTreeMap<u32, usize> {
    pairs.iter().copied().collect()
}

#[test]
fn the_fullest_instance_with_room_is_chosen() {
    assert_eq!(choose(&counts(&[(1, 5), (2, 12), (3, 4)])), 2);
    assert_eq!(choose(&counts(&[(1, MOST_IN_ONE), (2, 3)])), 2);
    // As full as each other: the lowest number.
    assert_eq!(choose(&counts(&[(1, 7), (2, 7)])), 1);
}

#[test]
fn a_new_instance_takes_the_lowest_number_free() {
    assert_eq!(choose(&counts(&[])), 1);
    assert_eq!(choose(&counts(&[(1, MOST_IN_ONE)])), 2);
    let full = [(1, MOST_IN_ONE), (2, MOST_IN_ONE), (4, MOST_IN_ONE)];
    assert_eq!(choose(&counts(&full)), 3);
}

/// Someone in the inn's instance `number`, as character `n`.
fn in_instance(n: u128, number: u32) -> Client {
    let mut test = TestClient::new();
    test.send(&[ClientMessage::DevToInn]);
    let mut client = test.client;
    client.character_id = Some(CharacterId(Id::for_test(n)));
    client.visit.as_mut().expect("in the inn").id = SiteId::InnInstance(number);
    client
}

/// Character `n`, not in the inn yet, grouped with `mates`.
fn coming(n: u128, mates: &[u128]) -> Client {
    let (_end, link) = local_pair();
    let mut client = Client::new(link, Some(CharacterId(Id::for_test(n))));
    client.set_mates_for_test(mates.iter().map(|&m| Id::for_test(m)).collect());
    client
}

#[test]
fn going_in_joins_a_group_mates_instance() {
    // Instance 1 is fuller, but the group mate is in 2.
    let mut clients = vec![in_instance(1, 1), in_instance(2, 1), in_instance(3, 2)];
    clients.push(coming(9, &[3]));
    assert_eq!(instance_for(&clients, 3), (2, false));
    // Without the group, the fullest.
    clients[3].set_mates_for_test(Vec::new());
    assert_eq!(instance_for(&clients, 3), (1, false));
}

#[test]
fn a_group_mates_full_instance_is_passed_over() {
    let mut clients: Vec<Client> = (0..MOST_IN_ONE as u128)
        .map(|n| in_instance(n + 1, 1))
        .collect();
    clients.push(in_instance(100, 2));
    clients.push(coming(200, &[1]));
    let i = clients.len() - 1;
    assert_eq!(instance_for(&clients, i), (2, false));
}
