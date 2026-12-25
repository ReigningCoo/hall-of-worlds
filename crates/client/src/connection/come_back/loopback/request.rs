//! One request to the login listener: only its first line matters, and only
//! `GET /login` with the login's state and a receipt is good.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

use shared::protocol::LoginReceipt;

use super::super::receipt_in::receipt_in;

/// The longest a request's first line may be.
const LONGEST_LINE: usize = 4096;

/// The most of a request that is read: a browser may send many cookies here,
/// as other programs on this computer have set them for the same address.
const MOST_READ: usize = 256 * 1024;

/// How long a browser has to send it.
const SEND_WITHIN: Duration = Duration::from_secs(2);

/// Answers a connection with a plain page: the receipt it brought, if it is
/// for the login with this `state`.
pub(super) fn answer(mut stream: TcpStream, state: Option<&str>) -> Option<LoginReceipt> {
    let line = read(&mut stream)?;
    let receipt = state.and_then(|state| receipt_asked(&line, state));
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

/// The request's first line, if it comes soon enough and isn't too long. The
/// headers after it are read too, as a browser may not show the answer to a
/// request it hasn't finished sending, but nothing depends on them.
fn read(stream: &mut TcpStream) -> Option<String> {
    let until = Instant::now() + SEND_WITHIN;
    // Windows gives it the listener's setting.
    stream.set_nonblocking(false).ok()?;
    stream.set_write_timeout(Some(SEND_WITHIN)).ok()?;
    let mut request: Vec<u8> = Vec::new();
    let line = loop {
        if let Some(end) = request.windows(2).position(|end| end == b"\r\n") {
            break String::from_utf8(request[..end].to_vec()).ok()?;
        }
        if request.len() > LONGEST_LINE {
            return None;
        }
        read_more(stream, &mut request, until)?;
    };
    // Only the end of what came before may be part of the blank line.
    let mut looked = 0;
    while !request[looked..].windows(4).any(|end| end == b"\r\n\r\n") {
        looked = request.len().saturating_sub(3);
        if request.len() > MOST_READ || read_more(stream, &mut request, until).is_none() {
            break;
        }
    }
    Some(line)
}

/// Reads what has come next onto the end of `request`: `None` if nothing does
/// before `until`.
fn read_more(stream: &mut TcpStream, request: &mut Vec<u8>, until: Instant) -> Option<()> {
    let mut part = [0; 1024];
    let left = until.checked_duration_since(Instant::now())?;
    stream
        .set_read_timeout(Some(left.max(Duration::from_millis(1))))
        .ok()?;
    let read = stream.read(&mut part).ok().filter(|read| *read > 0)?;
    request.extend_from_slice(&part[..read]);
    Some(())
}

/// The receipt in a request for `/login`, if it has this `state` too.
fn receipt_asked(line: &str, state: &str) -> Option<LoginReceipt> {
    let query = line
        .strip_prefix("GET /login?")?
        .strip_suffix(" HTTP/1.1")?;
    receipt_in(query, state)
}
