use std::io::{Read, Write};
use std::net::TcpStream;

use super::*;

const RECEIPT: LoginReceipt = LoginReceipt([7; 32]);

/// A listener waiting for the login "one", and its port.
fn waiting() -> (Way, u16) {
    let (mut way, back) = Way::open().unwrap();
    way.expect("one");
    let ComeBack::Loopback { port } = back else {
        panic!("{back:?}");
    };
    (way, port)
}

/// What the listener answers to this as a request ("" if it only hangs up).
fn ask(port: u16, request: &str) -> String {
    let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
    let _ = stream.write_all(request.as_bytes());
    let mut answer = String::new();
    let _ = stream.read_to_string(&mut answer);
    answer
}

fn get(port: u16, path: &str) -> String {
    ask(
        port,
        &format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n"),
    )
}

fn good() -> String {
    format!("/login?state=one&receipt={}", RECEIPT.to_hex())
}

/// Whether the listener has closed, given a moment to.
fn closes(port: u16) -> bool {
    (0..100).any(|_| {
        thread::sleep(Duration::from_millis(20));
        TcpStream::connect((Ipv4Addr::LOCALHOST, port)).is_err()
    })
}

#[test]
fn the_receipt_is_taken_once_and_the_listener_closes() {
    let (way, port) = waiting();
    assert!(way.receipt().is_none());
    let answer = get(port, &good());
    assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");
    assert!(answer.contains("no-store") && !answer.contains(&RECEIPT.to_hex()));
    let mut receipt = None;
    for _ in 0..100 {
        receipt = receipt.or_else(|| way.receipt());
        thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(receipt, Some(RECEIPT));
    assert!(closes(port));
}

#[test]
fn anything_else_is_turned_away_and_it_goes_on_listening() {
    let (way, port) = waiting();
    let receipt = RECEIPT.to_hex();
    for path in [
        "/".to_owned(),
        "/login".to_owned(),
        "/login?state=one".to_owned(),
        "/login?state=one&receipt=abc".to_owned(),
        format!("/login?state=two&receipt={receipt}"),
        format!("/login?receipt={receipt}"),
        format!("/other?state=one&receipt={receipt}"),
    ] {
        let answer = get(port, &path);
        assert!(answer.starts_with("HTTP/1.1 404"), "{path}: {answer}");
    }
    let post = format!("POST {} HTTP/1.1\r\n\r\n", good());
    assert!(ask(port, &post).starts_with("HTTP/1.1 404"));
    // Too long a first line: not read to its end.
    let long = format!("GET {}&x={} HTTP/1.1\r\n\r\n", good(), "x".repeat(8000));
    assert!(!ask(port, &long).contains("200"));
    assert!(way.receipt().is_none());
    assert!(get(port, &good()).starts_with("HTTP/1.1 200"));
}

#[test]
fn nothing_is_taken_before_the_servers_state_is_known() {
    let (_way, back) = Way::open().unwrap();
    let ComeBack::Loopback { port } = back else {
        panic!("{back:?}");
    };
    assert!(get(port, &good()).starts_with("HTTP/1.1 404"));
}

#[test]
fn a_connection_that_says_nothing_is_dropped() {
    let (_way, port) = waiting();
    let _silent = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
    let began = Instant::now();
    assert!(get(port, &good()).starts_with("HTTP/1.1 200"));
    assert!(began.elapsed() < Duration::from_secs(10));
}

#[test]
fn giving_up_closes_the_listener() {
    let (way, port) = waiting();
    drop(way);
    assert!(closes(port));
}

#[test]
fn a_browser_with_many_cookies_is_answered() {
    let (_way, port) = waiting();
    let cookies = "x".repeat(20_000);
    let request = format!("GET {} HTTP/1.1\r\nCookie: {cookies}\r\n\r\n", good());
    assert!(ask(port, &request).starts_with("HTTP/1.1 200"));
}
