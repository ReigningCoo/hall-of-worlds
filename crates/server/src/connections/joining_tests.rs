//! Guests and characters as they come: what is saved of them and when, a lost
//! save, and a full server.

use shared::protocol::{ClientLink, ClientMessage, Credentials, GuestToken, ServerMessage};
use shared::protocol::{NewCharacter, local_pair};

use super::tests::{HELLO, MAKES, answers, tick, tick_on, world_in_memory};
use super::{Connections, Phase};
use crate::accounts::{Accounts, LoginKey};
use crate::save_queue::SaveQueue;
use crate::saves::SaveKey;
use crate::{ServerOptions, ServerWorld};

fn guest(token: u8) -> ClientMessage {
    ClientMessage::Login(Credentials::Guest(GuestToken([token; 32])))
}

fn make(name: &str) -> ClientMessage {
    ClientMessage::CreateCharacter(NewCharacter {
        name: name.into(),
        kind: shared::creature::CreatureKind::Human,
        gender: shared::gender::Gender::Neutral,
        appearance: Default::default(),
        build: shared::sheet::Build::CENTRED,
        difficulty: shared::difficulty::Difficulty::Normal,
    })
}

fn saved_through(queue: &SaveQueue) -> Connections {
    Connections::new(Accounts::new(Some(queue.clone()), Default::default()).unwrap())
}

/// A client that sends these.
fn client(connections: &mut Connections, sent: &[ClientMessage]) -> ClientLink {
    let (end, link) = local_pair();
    connections.add(link);
    for message in sent {
        end.send(message);
    }
    end
}

/// A server two can play on.
fn tick_for_two(connections: Connections, world: ServerWorld) -> (Connections, ServerWorld) {
    let options = ServerOptions {
        guests: true,
        player_limit: 2,
        ..Default::default()
    };
    tick_on(connections, world, options)
}

fn welcomed(told: &[ServerMessage]) -> bool {
    told.iter()
        .any(|it| matches!(it, ServerMessage::Welcome { .. }))
}

#[test]
fn a_guest_is_saved_only_once_they_make_a_character() {
    let (_backend, queue, world) = world_in_memory();
    let mut connections = saved_through(&queue);
    let end = client(&mut connections, &[MAKES, guest(1)]);
    let (connections, world) = tick(connections, world);
    assert_eq!(queue.accounts().unwrap(), []);
    let login = SaveKey::Login(LoginKey::Guest(GuestToken([1; 32])).hash());
    assert_eq!(queue.load(&login).unwrap(), None);

    end.send(&make("Ash"));
    let (mut connections, world) = tick(connections, world);
    assert!(welcomed(&answers(&end)));
    assert_eq!(queue.accounts().unwrap().len(), 1);
    assert!(queue.load(&login).unwrap().is_some());

    // One who only looks leaves nothing, in memory either.
    let looking = client(&mut connections, &[MAKES, guest(2)]);
    let (connections, world) = tick(connections, world);
    drop(looking);
    let (mut connections, _world) = tick(connections, world);
    assert_eq!(queue.accounts().unwrap().len(), 1);
    let key = LoginKey::Guest(GuestToken([2; 32]));
    assert_eq!(connections.accounts.login_of(&key).unwrap(), None);
}

#[test]
fn a_character_is_saved_as_soon_as_they_join() {
    let (_backend, queue, world) = world_in_memory();
    let mut connections = saved_through(&queue);
    let _end = client(&mut connections, &[MAKES, guest(1), make("Ash")]);
    let (connections, _world) = tick(connections, world);
    let ash = connections.clients[0].character_id.unwrap();
    assert!(queue.load(&SaveKey::Character(ash)).unwrap().is_some());
}

#[test]
fn a_character_whose_save_is_broken_gives_up_their_place() {
    let (backend, queue, world) = world_in_memory();
    let mut connections = saved_through(&queue);
    let end = client(&mut connections, &[MAKES, guest(1), make("Ash")]);
    let (connections, world) = tick(connections, world);
    let ash = connections.clients[0].character_id.unwrap();
    drop(end);
    let (mut connections, world) = tick(connections, world);
    assert!(queue.flush(std::time::Duration::from_secs(5)));
    let key = SaveKey::Character(ash);
    backend.broken.lock().unwrap().insert(key.clone());

    let end = client(&mut connections, &[MAKES, guest(1)]);
    let (connections, world) = tick(connections, world);
    let told = answers(&end);
    assert!(
        matches!(
            told.last(),
            Some(ServerMessage::Characters { list, can_create: true, .. }) if list.is_empty()
        ),
        "{told:?}"
    );
    // Kept for the server's owner to look at.
    assert_eq!(*backend.aside.lock().unwrap(), [key]);
    end.send(&make("Ash"));
    tick(connections, world);
    assert!(welcomed(&answers(&end)));
}

#[test]
fn coming_back_to_a_full_server_takes_ones_own_place() {
    let (_backend, queue, world) = world_in_memory();
    let mut connections = saved_through(&queue);
    let _first = client(&mut connections, &[HELLO, guest(1)]);
    let _second = client(&mut connections, &[HELLO, guest(2)]);
    let (mut connections, world) = tick_for_two(connections, world);
    // The first's connection dropped, and the server hasn't noticed yet.
    let again = client(&mut connections, &[HELLO, guest(1)]);
    let (connections, _world) = tick_for_two(connections, world);
    assert!(welcomed(&answers(&again)));
    assert_eq!(connections.clients.len(), 2);
}

#[test]
fn a_character_made_as_the_server_fills_up_can_be_made_again() {
    let (_backend, queue, world) = world_in_memory();
    let mut connections = saved_through(&queue);
    let first = client(&mut connections, &[HELLO, guest(1)]);
    let _second = client(&mut connections, &[HELLO, guest(2)]);
    let third = client(&mut connections, &[MAKES, guest(3), make("Ash")]);
    let (connections, world) = tick_for_two(connections, world);
    let told = answers(&third);
    assert!(
        matches!(told.last(), Some(ServerMessage::CharacterRefused(_))),
        "{told:?}"
    );
    assert_eq!(connections.clients[2].phase, Phase::Choosing);

    drop(first);
    let (connections, world) = tick_for_two(connections, world);
    third.send(&make("Ash"));
    tick_for_two(connections, world);
    assert!(welcomed(&answers(&third)));
}

#[test]
fn a_place_that_cant_be_reached_is_kept_for_next_time() {
    let (backend, queue, world) = world_in_memory();
    let id = crate::storage::SiteId::Dev {
        kind: shared::poi::PoiKind::Castle,
        seed: 1,
        ruin: 0,
    };
    let mut test = super::tests::TestClient::of(world);
    test.send(&[ClientMessage::DevEnterSite {
        kind: shared::poi::PoiKind::Castle,
        seed: 1,
        level: 0,
        ruin: 0,
    }]);
    assert!(test.client.visit.is_some());
    let world = test.leave();
    assert!(queue.flush(std::time::Duration::from_secs(5)));
    let seed = world.seed;
    drop(world);

    // After a restart, with only that site's save out of reach.
    let reopen = || {
        let storage = crate::storage::Storage::new(queue.clone(), seed.id());
        ServerWorld::open(seed, storage).unwrap()
    };
    let key = SaveKey::Site(seed.id(), id);
    backend.out_of_reach.lock().unwrap().insert(key);
    let test = super::tests::TestClient::of(reopen());
    assert!(matches!(
        test.welcome.last(),
        Some(ServerMessage::Refused(_))
    ));
    drop(test.leave());
    assert!(queue.flush(std::time::Duration::from_secs(5)));

    backend.out_of_reach.lock().unwrap().clear();
    let test = super::tests::TestClient::of(reopen());
    assert_eq!(test.client.visit.as_ref().map(|visit| visit.id()), Some(id));
}

#[test]
fn deleting_a_character_stops_whoever_is_playing_it() {
    let (_backend, queue, world) = world_in_memory();
    let mut connections = saved_through(&queue);
    let playing = client(&mut connections, &[MAKES, guest(1), make("Ash")]);
    let (mut connections, world) = tick(connections, world);
    let ash = connections.clients[0].character_id.unwrap();
    answers(&playing);

    let other = client(&mut connections, &[MAKES, guest(1)]);
    other.send(&ClientMessage::DeleteCharacter { id: ash });
    let (connections, _world) = tick(connections, world);
    let told = answers(&playing);
    assert!(
        matches!(told.last(), Some(ServerMessage::Refused(_))),
        "{told:?}"
    );
    assert_eq!(connections.clients.len(), 1);
    assert_eq!(connections.clients[0].phase, Phase::Choosing);
    assert!(queue.flush(std::time::Duration::from_secs(5)));
    assert!(queue.load(&SaveKey::Character(ash)).unwrap().is_none());
}
