use std::net::{TcpListener, TcpStream};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use shared::protocol::{
    ClientMessage, OnlineSettings, OnlineState, PROTOCOL_VERSION, SOCKET_PATH, ServerMessage, wired,
};
use tungstenite::Message as WsMessage;

use super::*;
use crate::ServerWorld;
use crate::connections::tests::{GUEST, HELLO};
use crate::network::tests::{postcard_bytes, trusting_client};
use crate::storage::tests::TestFolder;

#[test]
fn an_embedded_server_welcomes_its_client_and_saves_when_it_leaves() {
    let folder = TestFolder::new();
    let seed = WorldSeed::new(99);
    let (client, server) = start_embedded(seed, Some(folder.0.clone()), Default::default());
    assert!(client.send(&ClientMessage::Hello {
        protocol: PROTOCOL_VERSION,
        makes_characters: false,
        difficulty: shared::difficulty::Difficulty::Normal,
    }));
    assert!(client.send(&ClientMessage::DevTeleport { x: 5, y: 6 }));
    let deadline = Instant::now() + Duration::from_secs(10);
    let next_answer = || loop {
        if let Some(message) = client.receive().expect("still connected") {
            break message;
        }
        assert!(Instant::now() < deadline, "no answer from the server");
        thread::sleep(Duration::from_millis(10));
    };
    let world = ServerWorld::new(seed).info();
    // The clock has been running since the server started.
    let ServerMessage::Welcome {
        time,
        server_clock,
        debug_tools,
        role,
        ..
    } = next_answer()
    else {
        panic!("no welcome");
    };
    // Its player is its Owner, with the debug tools.
    let every = debug_tools.len() == shared::role::DebugTool::ALL.len();
    assert!(every && role.id.is(shared::role::OWNER), "{role:?}");
    let clock = time.minutes(server_clock);
    assert!((0.0..30.0).contains(&clock), "{clock}");
    let _ = world;
    // Not leaving before the teleport is dealt with: a server still
    // welcoming a client that has gone doesn't read what it sent next.
    let teleported = ServerMessage::Teleported { x: 5, y: 6 };
    while next_answer() != teleported {}

    // Leaving: the server saves and stops, so dropping it returns.
    drop(client);
    drop(server);
    // The one character there is, whatever their id.
    let saved = std::fs::read_dir(folder.0.join("characters"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap();
    let character = std::fs::read_to_string(saved.path()).unwrap();
    assert!(character.contains("world_position: (5, 6)"), "{character}");
}

/// A port nothing is using.
fn free_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.local_addr().unwrap().port()
}

/// Open to this computer only.
fn only_here(port: u16) -> OnlineSettings {
    OnlineSettings {
        bind_address: "127.0.0.1".into(),
        port,
        // A test never asks a real router.
        upnp: false,
        ..Default::default()
    }
}

/// What the host is told next of being open to others.
fn next_online(client: &ClientLink) -> OnlineState {
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        if let Some(ServerMessage::Online(state)) = client.receive().expect("still connected") {
            break state;
        }
        assert!(Instant::now() < deadline, "no answer from the server");
        thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn its_player_can_open_it_to_others_and_close_it_again() {
    use shared::protocol::RouterPort;

    let folder = TestFolder::new();
    let (client, server) = start_embedded(
        WorldSeed::new(99),
        Some(folder.0.clone()),
        Default::default(),
    );
    assert!(client.send(&ClientMessage::Hello {
        protocol: PROTOCOL_VERSION,
        makes_characters: false,
        difficulty: shared::difficulty::Difficulty::Normal,
    }));
    let next_online = || next_online(&client);
    let port = free_port();
    assert!(client.send(&ClientMessage::SetOnline(Some(only_here(port)))));
    let OnlineState::Online {
        fingerprint,
        router,
        ..
    } = next_online()
    else {
        panic!("not online");
    };
    assert_eq!(fingerprint.len(), 64);
    assert_eq!(router, RouterPort::Off);
    assert!(TcpStream::connect(("127.0.0.1", port)).is_ok());

    assert!(client.send(&ClientMessage::SetOnline(None)));
    assert_eq!(next_online(), OnlineState::Offline);
    assert!(TcpStream::connect(("127.0.0.1", port)).is_err());
    drop(client);
    drop(server);
}

#[test]
fn it_stops_when_its_player_leaves_whoever_else_is_playing() {
    let folder = TestFolder::new();
    let (client, server) = start_embedded(
        WorldSeed::new(99),
        Some(folder.0.clone()),
        Default::default(),
    );
    assert!(client.send(&HELLO));
    let port = free_port();
    assert!(client.send(&ClientMessage::SetOnline(Some(only_here(port)))));
    assert!(matches!(next_online(&client), OnlineState::Online { .. }));

    // A guest comes to play.
    let (mut socket, _) = tungstenite::client_tls_with_config(
        format!("wss://localhost:{port}{SOCKET_PATH}"),
        TcpStream::connect(("127.0.0.1", port)).unwrap(),
        None,
        Some(tungstenite::Connector::Rustls(trusting_client())),
    )
    .unwrap();
    for message in [HELLO, GUEST] {
        let bytes = postcard_bytes(&message);
        socket.send(WsMessage::Binary(bytes.into())).unwrap();
    }
    // What the guest is told, until the socket closes.
    let (told, hears) = mpsc::channel();
    thread::spawn(move || {
        let (link, wire) = wired::<ClientMessage, ServerMessage>();
        while let Ok(message) = socket.read() {
            if let WsMessage::Binary(bytes) = message {
                wire.deliver(bytes.to_vec());
                let _ = told.send(link.receive().unwrap().unwrap());
            }
        }
    });
    let hears_until = |wanted: fn(&ServerMessage) -> bool| {
        let limit = Duration::from_secs(20);
        while !wanted(&hears.recv_timeout(limit).expect("told in time")) {}
    };
    hears_until(|message| matches!(message, ServerMessage::Welcome { .. }));

    drop(client);
    let (stopped, stops) = mpsc::channel();
    thread::spawn(move || {
        drop(server);
        let _ = stopped.send(());
    });
    stops
        .recv_timeout(Duration::from_secs(20))
        .expect("the server stops");
    hears_until(|message| matches!(message, ServerMessage::GoingOffline(_)));
    // Both characters were saved.
    let saved = std::fs::read_dir(folder.0.join("characters")).unwrap();
    assert_eq!(saved.count(), 2);
}
