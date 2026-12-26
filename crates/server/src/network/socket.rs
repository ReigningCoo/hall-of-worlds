//! Carrying messages over one WebSocket: sending, pinging and logging trouble.

use axum::Extension;
use axum::extract::State;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use bevy::prelude::*;
use shared::protocol::{Backlog, ClientMessage, ServerMessage, counted};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use super::places::Place;
use super::{MAX_MESSAGE, NO_ANSWER_AFTER, Sockets};
use crate::latency::{Latency, Pings};

/// How much of what a client sent may be unread by the game (`Backlog`) before
/// no more is read from its socket: the most of it a game held up for some
/// seconds leaves waiting, many times over.
const MOST_UNREAD: usize = 256 * 1024;

/// How soon to look again whether the game has caught up.
const LOOK_AGAIN: Duration = Duration::from_millis(10);

/// How much may wait to be sent to a client: more than any level takes. One
/// that falls further behind is dropped, and connects again.
const MOST_UNSENT: usize = 32 * 1024 * 1024;

/// A request to open a WebSocket, which keeps its connection's place until it
/// closes, and one among those playing from its address (or the one a proxy
/// says).
pub(super) async fn upgrade(
    upgrade: WebSocketUpgrade,
    Extension(place): Extension<Arc<Place>>,
    State(sockets): State<Sockets>,
    headers: HeaderMap,
) -> Response {
    let Some(playing) = sockets.places.play(&place, &headers) else {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    };
    upgrade
        .max_message_size(MAX_MESSAGE)
        // Else a message in one frame is taken in whole before it is measured.
        .max_frame_size(MAX_MESSAGE)
        .on_upgrade(async move |socket| {
            carry(socket, sockets).await;
            drop((place, playing));
        })
}

/// Sends a message, or why it didn't go: it failed, or the client isn't
/// taking it. (Never an address: it is logged.)
async fn send(socket: &mut WebSocket, message: Message, limit: Duration) -> Result<(), String> {
    match tokio::time::timeout(limit, socket.send(message)).await {
        Ok(Ok(())) => Ok(()),
        Ok(Err(error)) => Err(format!("sending failed: {error}")),
        Err(_) => Err("it isn't taking what is sent".to_owned()),
    }
}

/// Logs a connection going into trouble or coming out of it.
pub(super) fn log_trouble(number: u64, latency: &Latency, troubled: bool) {
    let round_trip = latency.smoothed_ms().unwrap_or_default();
    let jitter = latency.jitter_ms();
    if troubled {
        warn!(
            "Connection {number} is in trouble: round trips {round_trip:.0} ms, varying by {jitter:.0} ms"
        );
    } else {
        info!(
            "Connection {number} is over its trouble: round trips {round_trip:.0} ms, varying by {jitter:.0} ms"
        );
    }
}

/// Carries one client's messages between its WebSocket and its link, until
/// either side goes or the client falls silent. Pings are answered here
/// instead, and this times its own.
async fn carry(mut socket: WebSocket, sockets: Sockets) {
    let (outgoing, mut to_socket) = tokio::sync::mpsc::unbounded_channel::<Vec<u8>>();
    let unsent = Arc::new(Backlog::default());
    let (link, to_link) = counted({
        let unsent = unsent.clone();
        move |bytes: Vec<u8>| unsent.add(bytes.len()) <= MOST_UNSENT && outgoing.send(bytes).is_ok()
    });
    if sockets.new_connections.send(link).is_err() {
        return;
    }
    let number = sockets.connections.fetch_add(1, Ordering::Relaxed) + 1;
    let limit = sockets.silent_after;
    let mut pings = Pings::new();
    let mut latency = Latency::default();
    let mut last_heard = Instant::now();
    let mut ping = tokio::time::interval(sockets.ping_every);
    // After a hold-up, carry on rather than sending the missed ones in a burst.
    ping.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    let ended = loop {
        tokio::select! {
            // The rest waits in the socket until the game has caught up.
            _ = tokio::time::sleep(LOOK_AGAIN), if to_link.unread() >= MOST_UNREAD => {
                last_heard = Instant::now();
            }
            incoming = socket.recv(), if to_link.unread() < MOST_UNREAD => {
                last_heard = Instant::now();
                match incoming {
                    Some(Ok(Message::Binary(bytes))) => {
                        if let Some(sent) = ClientMessage::read_ping(&bytes) {
                            let pong = ServerMessage::pong_bytes(sent, sockets.clock.seconds());
                            let pong = Message::Binary(pong.into());
                            if let Err(why) = send(&mut socket, pong, limit).await {
                                break why;
                            }
                        } else if !to_link.deliver(bytes.to_vec()) {
                            break "the game dropped it".to_owned();
                        }
                    }
                    Some(Ok(Message::Pong(payload))) => {
                        if let Some(round_trip) = pings.answered(&payload, last_heard) {
                            debug!("Connection {number} ping: {:.1} ms", round_trip.as_secs_f64() * 1000.0);
                            if let Some(troubled) = latency.measured(round_trip) {
                                log_trouble(number, &latency, troubled);
                            }
                        }
                    }
                    // Text isn't part of the game; pings are answered by the
                    // library.
                    Some(Ok(Message::Text(_) | Message::Ping(_))) => {}
                    Some(Ok(Message::Close(_))) => break "the client closed it".to_owned(),
                    Some(Err(error)) => break format!("reading failed: {error}"),
                    None => break "the client went".to_owned(),
                }
            }
            outgoing = to_socket.recv() => match outgoing {
                Some(bytes) => {
                    unsent.take(bytes.len());
                    let message = Message::Binary(bytes.into());
                    if let Err(why) = send(&mut socket, message, limit).await {
                        break why;
                    }
                }
                // The game has dropped this client.
                None => {
                    let _ = send(&mut socket, Message::Close(None), limit).await;
                    break "the game dropped it".to_owned();
                }
            },
            _ = ping.tick() => {
                let now = Instant::now();
                if now.duration_since(last_heard) >= limit {
                    break "it has gone silent".to_owned();
                }
                if unsent.room() > MOST_UNSENT {
                    break "too much waits to be sent to it".to_owned();
                }
                if pings
                    .waiting_since()
                    .is_some_and(|sent| now.duration_since(sent) >= NO_ANSWER_AFTER)
                    && let Some(troubled) = latency.no_answer()
                {
                    log_trouble(number, &latency, troubled);
                }
                let payload = pings.next(now).to_vec();
                let ping = Message::Ping(payload.into());
                if let Err(why) = send(&mut socket, ping, limit).await {
                    break why;
                }
            }
        }
    };
    match latency.smoothed_ms() {
        Some(round_trip) => info!(
            "Connection {number} ended: {ended} (round trips {round_trip:.0} ms, varying by {:.0} ms)",
            latency.jitter_ms()
        ),
        None => info!("Connection {number} ended: {ended}"),
    }
    // Dropping `to_link` tells the game the client has gone.
}
