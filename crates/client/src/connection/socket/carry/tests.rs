use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::channel;
use std::thread;

use super::super::super::ping::LatestPong;
use super::super::super::silence::SILENT_AFTER;
use super::*;

/// The most any wait in a test may take.
const PATIENCE: Duration = Duration::from_secs(30);

/// A client's socket that never waits, and the server's end of it.
fn pair() -> (WebSocket<TcpStream>, WebSocket<TcpStream>) {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let at = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        stream.set_read_timeout(Some(PATIENCE)).unwrap();
        tungstenite::accept(stream).unwrap()
    });
    let stream = TcpStream::connect(at).unwrap();
    let (client, _) = tungstenite::client(format!("ws://{at}/ws"), stream).unwrap();
    client.get_ref().set_nonblocking(true).unwrap();
    (client, server.join().unwrap())
}

/// The next binary message that isn't a ping of ours.
fn next(server: &mut WebSocket<TcpStream>) -> Vec<u8> {
    loop {
        if let Message::Binary(bytes) = server.read().unwrap()
            && shared::protocol::ClientMessage::read_ping(&bytes).is_none()
        {
            return bytes.to_vec();
        }
    }
}

#[test]
fn messages_arrive_whole_however_slowly_they_are_taken() {
    let (mut client, mut server) = pair();
    let (to_socket, from_link) = channel();
    let (to_link, from_socket) = channel();
    let carrying = thread::spawn(move || {
        let pinger = Pinger::new(LatestPong::default());
        let silence = Silence::new(SILENT_AFTER);
        carry(&mut client, &from_link, &to_link, &pinger, silence)
    });
    // More than the network holds at once, while the server isn't reading.
    let large: Vec<u8> = (0..8_000_000_u32).map(|n| (n % 251) as u8).collect();
    to_socket.send(large.clone()).unwrap();
    to_socket.send(vec![7; 3]).unwrap();
    thread::sleep(Duration::from_millis(100));
    // Taken before anything is read: a blocked send never stops reading.
    server.send(Message::Binary(vec![9; 5].into())).unwrap();
    assert_eq!(from_socket.recv_timeout(PATIENCE).unwrap(), vec![9; 5]);
    assert!(next(&mut server) == large, "the large message, whole");
    assert_eq!(next(&mut server), vec![7; 3]);
    // And the other way.
    server.send(Message::Binary(large.clone().into())).unwrap();
    assert!(from_socket.recv_timeout(PATIENCE).unwrap() == large);
    drop(to_socket);
    assert!(matches!(carrying.join().unwrap(), Ended::HungUp));
}

#[test]
fn an_ending_says_why() {
    let (mut client, mut server) = pair();
    let (_to_socket, from_link) = channel();
    let (to_link, _from_socket) = channel();
    server.close(None).unwrap();
    let pinger = Pinger::new(LatestPong::default());
    let silence = Silence::new(SILENT_AFTER);
    let ended = carry(&mut client, &from_link, &to_link, &pinger, silence);
    assert!(matches!(ended, Ended::Closed(None)), "{ended}");
    assert_eq!(ended.to_string(), "the server closed it");
}

#[test]
fn a_server_that_says_nothing_is_given_up_on() {
    // Still connected, but never answering a ping.
    let (mut client, _server) = pair();
    let (_to_socket, from_link) = channel();
    let (to_link, _from_socket) = channel();
    let pinger = Pinger::new(LatestPong::default());
    let silence = Silence::new(Duration::from_millis(200));
    let ended = carry(&mut client, &from_link, &to_link, &pinger, silence);
    assert!(matches!(ended, Ended::Silent), "{ended}");
}
