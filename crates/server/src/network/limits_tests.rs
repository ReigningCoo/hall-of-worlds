//! The limits on connections and on what one sends, over real sockets.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use shared::protocol::{ClientMessage, SOCKET_PATH, ServerLink, ServerMessage, wired};
use tungstenite::Message as WsMessage;
use tungstenite::client::IntoClientRequest;

use super::places::Places;
use super::routes::{Stop, serve};
use super::{ConnectionLimits, Heartbeat, PING_EVERY, SILENT_AFTER, Sockets};
use crate::clock::ServerClock;

const SOON: Duration = Duration::from_secs(10);

/// A plain port with these limits, and the links of who connects.
fn serve_with(limits: ConnectionLimits) -> (SocketAddr, Receiver<ServerLink>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let (new_connections, accepted) = mpsc::channel();
    let sockets = Sockets {
        new_connections,
        clock: ServerClock::new(0.0),
        connections: Arc::default(),
        heartbeat: Heartbeat::default(),
        ping_every: PING_EVERY,
        places: Places::new(limits),
        silent_after: SILENT_AFTER,
        logins: None,
        stats: None,
    };
    let stop = Stop::Signal(Arc::default());
    std::thread::spawn(move || serve(Some(listener), None, None, sockets, stop));
    (address, accepted)
}

/// How long until the server closes this connection.
fn until_closed(mut stream: TcpStream) -> Duration {
    let started = Instant::now();
    stream.set_read_timeout(Some(SOON)).unwrap();
    let _ = stream.read_to_end(&mut Vec::new());
    started.elapsed()
}

#[test]
fn a_connection_that_doesnt_ask_in_time_is_closed() {
    let (address, _links) = serve_with(ConnectionLimits {
        ask_within: Duration::from_millis(300),
        ..Default::default()
    });
    // Nothing at all, half a request, and nothing more after an answer.
    let asked = format!("GET {} HTTP/1.1\r\nHost: a\r\n\r\n", super::HEALTH_PATH);
    for sent in ["", "GET / HTTP/1.1\r\nHost: a\r\n", asked.as_str()] {
        let mut stream = TcpStream::connect(address).unwrap();
        stream.write_all(sent.as_bytes()).unwrap();
        assert!(until_closed(stream) < SOON, "still open after {sent:?}");
    }
}

/// A WebSocket opened by a player a proxy says is at `address`.
fn open_from(
    server: SocketAddr,
    address: &str,
) -> Result<tungstenite::WebSocket<TcpStream>, String> {
    let url = format!("ws://{server}{SOCKET_PATH}");
    let mut request = url.into_client_request().unwrap();
    let headers = request.headers_mut();
    headers.insert("x-real-ip", address.parse().unwrap());
    tungstenite::client(request, TcpStream::connect(server).unwrap())
        .map(|(socket, _)| socket)
        .map_err(|error| error.to_string())
}

#[test]
fn a_socket_keeps_its_place_until_it_closes() {
    let (server, links) = serve_with(ConnectionLimits {
        per_address: 1,
        behind_proxy: true,
        address_header: Some("x-real-ip".try_into().unwrap()),
        ..Default::default()
    });
    let mut first = open_from(server, "203.0.113.7").unwrap();
    let _link = links.recv_timeout(SOON).unwrap();
    assert!(open_from(server, "203.0.113.7").is_err());
    let _other = open_from(server, "203.0.113.8").unwrap();
    // Gone: another may come.
    let _ = first.close(None);
    drop(first);
    let started = Instant::now();
    while open_from(server, "203.0.113.7").is_err() {
        assert!(started.elapsed() < SOON);
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn what_the_game_hasnt_read_waits_and_all_of_it_arrives() {
    let (server, links) = serve_with(ConnectionLimits::default());
    let mut socket = open_from(server, "203.0.113.7").unwrap();
    let link = links.recv_timeout(SOON).unwrap();
    // More than may be unread at once, in order.
    const SENT: usize = 20_000;
    std::thread::spawn(move || {
        let (writer, wire) = wired::<ClientMessage, ServerMessage>();
        for number in 0..SENT as u64 {
            let ask = ClientMessage::DevKillMob {
                mob: shared::id::Id::stand_in(number),
            };
            writer.send(&ask);
            let bytes = wire.take().unwrap().unwrap();
            socket.send(WsMessage::Binary(bytes.into())).unwrap();
        }
        // Kept open until it has all been read.
        while socket.read().is_ok() {}
    });
    std::thread::sleep(Duration::from_millis(500));
    let started = Instant::now();
    let mut read = 0;
    while read < SENT {
        assert!(started.elapsed() < SOON, "only {read} arrived");
        match link.receive().unwrap() {
            Some(ClientMessage::DevKillMob { mob }) => {
                assert_eq!(mob, shared::id::Id::stand_in(read as u64));
                read += 1;
            }
            Some(other) => panic!("{other:?}"),
            None => std::thread::sleep(Duration::from_millis(5)),
        }
    }
}

#[test]
fn a_client_too_far_behind_is_dropped() {
    let (server, links) = serve_with(ConnectionLimits::default());
    // Opened, and never read from again.
    let _socket = open_from(server, "203.0.113.7").unwrap();
    let link = links.recv_timeout(SOON).unwrap();
    let much = ServerMessage::Refused("a".repeat(1024 * 1024));
    let taken = (0..200).take_while(|_| link.send(&much)).count();
    assert!((20..100).contains(&taken), "{taken} MB");
    let started = Instant::now();
    while link.receive().is_ok() {
        assert!(started.elapsed() < 4 * SOON);
        std::thread::sleep(Duration::from_millis(50));
    }
}
