//! One request to the login listener: only its first line matters, and only
//! `GET /login` with the login's state and a receipt is good.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

use shared::protocol::LoginReceipt;

/// The most of a request that is read.
const MOST_READ: usize = 4096;

/// How long a browser has to send it.
const SEND_WITHIN: Duration = Duration::from_secs(2);

/// Answers a connection with a plain page: the receipt it brought, if it is
/// for the login with this `state`.
pub(super) fn answer(mut stream: TcpStream, state: Option<&str>) -> Option<LoginReceipt> {
    let request = read(&mut stream)?;
    let receipt = state.and_then(|state| receipt_in(&request, state));
    let (status, said) = match receipt {
        Some(_) => (
            "200 OK",
            "Go back to the game to go on. You can close this page.",
        ),
        None => ("404 Not Found", "There is nothing here."),
    };
    let page = format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width\">\
         <title>Hall of Worlds</title></head>\
         <body style=\"font-family: sans-serif; margin: 3em auto; max-width: 30em\">\
         <h1>Hall of Worlds</h1><p>{said}</p></body></html>"
    );
    let answer = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\n\
         Content-Length: {}\r\nCache-Control: no-store\r\n\
         Referrer-Policy: no-referrer\r\nConnection: close\r\n\r\n{page}",
        page.len()
    );
    // The receipt counts even if the browser has gone.
    let _ = stream.write_all(answer.as_bytes());
    receipt
}

/// The request's headers, if they come soon enough and aren't too long.
fn read(stream: &mut TcpStream) -> Option<String> {
    let until = Instant::now() + SEND_WITHIN;
    // Windows gives it the listener's setting.
    stream.set_nonblocking(false).ok()?;
    stream.set_write_timeout(Some(SEND_WITHIN)).ok()?;
    let mut request = Vec::new();
    let mut part = [0; 1024];
    while !request.windows(4).any(|end| end == b"\r\n\r\n") {
        let left = until.checked_duration_since(Instant::now())?;
        stream
            .set_read_timeout(Some(left.max(Duration::from_millis(1))))
            .ok()?;
        let read = stream.read(&mut part).ok().filter(|read| *read > 0)?;
        request.extend_from_slice(&part[..read]);
        if request.len() > MOST_READ {
            return None;
        }
    }
    String::from_utf8(request).ok()
}

/// The receipt in a request for `/login`, if it has this `state` too. Both are
/// plain letters and digits, so nothing needs decoding.
fn receipt_in(request: &str, state: &str) -> Option<LoginReceipt> {
    let query = request
        .lines()
        .next()?
        .strip_prefix("GET /login?")?
        .strip_suffix(" HTTP/1.1")?;
    let value = |name: &str| {
        let mut pairs = query.split('&').filter_map(|pair| pair.split_once('='));
        pairs.find(|(key, _)| *key == name).map(|(_, value)| value)
    };
    if value("state")? != state {
        return None;
    }
    LoginReceipt::from_hex(value("receipt")?)
}
