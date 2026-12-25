//! Carrying messages over a WebSocket once it is open, until either side goes,
//! and why it ended (never an address: it is logged).
//!
//! The socket never waits (`set_nonblocking`): a read that times out instead
//! (`set_read_timeout`) can lose bytes on Windows, after which nothing on the
//! connection can be read (error 997, seen in the game; Windows' own
//! documentation says a socket is in an unknown state after such a time-out).

use std::fmt;
use std::io::{ErrorKind, Read, Write};
use std::sync::mpsc::{Receiver, Sender, TryRecvError};
use std::time::{Duration, Instant};

use tungstenite::{Error, Message, WebSocket};

use super::super::ping::{PING_EVERY, Pinger};
use super::super::silence::Silence;

/// Why carrying ended.
#[derive(Debug)]
pub(super) enum Ended {
    /// The game hung up.
    HungUp,
    /// The server closed it, with its reason if it gave one.
    Closed(Option<String>),
    /// Sending failed.
    Sending(Error),
    /// Reading failed.
    Reading(Error),
    /// Nothing came from the server for too long.
    Silent,
}

impl fmt::Display for Ended {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::HungUp => f.write_str("this side hung up"),
            Self::Closed(None) => f.write_str("the server closed it"),
            Self::Closed(Some(why)) => write!(f, "the server closed it: {why}"),
            Self::Sending(error) => write!(f, "sending failed: {error}"),
            Self::Reading(error) => write!(f, "reading failed: {error}"),
            Self::Silent => f.write_str("the server went silent"),
        }
    }
}

/// How long to rest when there is nothing to send or read.
const REST: Duration = Duration::from_millis(2);

/// Whether something sent went, or waits its turn in the socket (`false`)
/// because the network is not taking more just now. It is still sent whole, by
/// a later flush.
fn went(sent: tungstenite::Result<()>) -> tungstenite::Result<bool> {
    match sent {
        Ok(()) => Ok(true),
        Err(Error::Io(error)) if error.kind() == ErrorKind::WouldBlock => Ok(false),
        Err(error) => Err(error),
    }
}

/// Sends what the game sends and pings, and passes on what arrives, on a
/// socket that never waits, until the server's `silence` is too long.
pub(super) fn carry<S: Read + Write>(
    socket: &mut WebSocket<S>,
    from_link: &Receiver<Vec<u8>>,
    to_link: &Sender<Vec<u8>>,
    pinger: &Pinger,
    mut silence: Silence,
) -> Ended {
    let mut next_ping = Instant::now();
    // Whether everything sent has gone.
    let mut all_gone = true;
    loop {
        // Everything the game has sent, then whatever has arrived.
        loop {
            match from_link.try_recv() {
                Ok(bytes) => match went(socket.send(Message::Binary(bytes.into()))) {
                    Ok(gone) => all_gone = gone,
                    Err(error) => return Ended::Sending(error),
                },
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return Ended::HungUp,
            }
        }
        if Instant::now() >= next_ping {
            next_ping = Instant::now() + PING_EVERY;
            match went(socket.send(Message::Binary(pinger.ping().into()))) {
                Ok(gone) => all_gone = gone,
                Err(error) => return Ended::Sending(error),
            }
        }
        if !all_gone {
            match went(socket.flush()) {
                Ok(gone) => all_gone = gone,
                Err(error) => return Ended::Sending(error),
            }
        }
        let read = socket.read();
        if read.is_ok() {
            silence.heard();
        }
        match read {
            Ok(Message::Binary(bytes)) => {
                if !pinger.took_pong(&bytes) && to_link.send(bytes.to_vec()).is_err() {
                    return Ended::HungUp;
                }
            }
            Ok(Message::Close(why)) => {
                return Ended::Closed(why.map(|why| format!("{} {}", why.code, why.reason)));
            }
            Ok(_) => {}
            Err(Error::Io(error)) if error.kind() == ErrorKind::WouldBlock => {
                if silence.is_too_long() {
                    return Ended::Silent;
                }
                std::thread::sleep(REST);
            }
            Err(error) => return Ended::Reading(error),
        }
    }
}

#[cfg(test)]
mod tests;
