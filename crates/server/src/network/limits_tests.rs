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
use super::{ConnectionLimits, Heartbeat, PING_EVERY, SILENT_AFTER, Sockets, WebClient};
use crate::clock::ServerClock;
use crate::storage::tests::TestFolder;

const SOON: Duration = Duration::from_secs(10);

/// A plain port with these limits, and the links of who connects.
fn serve_with(limits: ConnectionLimits) -> (SocketAddr, Receiver<ServerLink>) {
    let (address, _, accepted) = start(limits, None);
    (address, accepted)
}

/// The same, serving a web client's files: with the places taken.
fn serve_files(limits: ConnectionLimits, web: Option<WebClient>) -> (SocketAddr, Arc<Places>) {
    let (address, places, _) = start(limits, web);
    (address, places)
}

fn start(
    limits: ConnectionLimits,
    web: Option<WebClient>,
) -> (SocketAddr, Arc<Places>, Receiver<ServerLink>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let (new_connections, accepted) = mpsc::channel();
    let places = Places::new(limits);
    let sockets = Sockets {
        new_connections,
        clock: ServerClock::new(0.0),
        connections: Arc::default(),
        heartbeat: Heartbeat::default(),
        ping_every: PING_EVERY,
        places: places.clone(),
        silent_after: SILENT_AFTER,
        logins: None,
        stats: None,
    };
    let stop = Stop::Signal(Arc::default());
    std::thread::spawn(move || serve(Some(listener), None, web, sockets, stop));
    (address, places, accepted)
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

#[test]
fn an_answer_nobody_reads_is_given_up() {
    // Far more than the system keeps for either side.
    let folder = TestFolder::new();
    std::fs::create_dir_all(&folder.0).unwrap();
    std::fs::write(folder.0.join("big.bin"), vec![7; 64 * 1024 * 1024]).unwrap();
    let web = WebClient {
        files: folder.0.clone(),
        history: None,
    };
    let limits = ConnectionLimits {
        in_all: 1,
        read_within: Duration::from_millis(500),
        ..Default::default()
    };
    let (address, places) = serve_files(limits, Some(web));
    let mut stream = TcpStream::connect(address).unwrap();
    let asked = format!("GET {}big.bin HTTP/1.1\r\nHost: a\r\n\r\n", super::WEB_PATH);
    stream.write_all(asked.as_bytes()).unwrap();
    // It has the answer's start, so is being answered.
    stream.read_exact(&mut [0; 12]).unwrap();
    assert_eq!(places.open(), 1);
    let started = Instant::now();
    while places.open() > 0 {
        assert!(started.elapsed() < SOON, "still kept");
        std::thread::sleep(Duration::from_millis(20));
    }
    drop(stream);
}

#[test]
fn a_frame_too_long_is_refused_before_it_is_sent() {
    let (server, links) = serve_with(ConnectionLimits::default());
    let mut socket = open_from(server, "203.0.113.7").unwrap();
    let _link = links.recv_timeout(SOON).unwrap();
    // The start of a masked binary frame of 1 MB, and none of it.
    let mut start = vec![0x82, 0xff];
    start.extend((1024 * 1024_u64).to_be_bytes());
    start.extend([0; 4]);
    socket.get_mut().write_all(&start).unwrap();
    let stream = socket.get_ref().try_clone().unwrap();
    assert!(until_closed(stream) < SOON);
}
