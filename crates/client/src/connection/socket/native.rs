//! Native: a link carried over a WebSocket, and why a connection is refused.

use shared::protocol::ClientLink;

use super::super::ping::LatestPong;
use super::super::ping::Pinger;
use super::super::silence::{SILENT_AFTER, Silence};

/// Native: a link carried over a WebSocket by a thread of its own, and where
/// the answers to its pings go. The thread ends (and the link reports `Closed`)
/// when either side goes. It doesn't depend on the game's frames, so the
/// connection and its timing carry on while the window is frozen.
#[cfg(not(target_arch = "wasm32"))]
pub(in crate::connection) fn open(
    url: &str,
    key: Option<(String, super::super::trust::KeyFrom)>,
) -> (ClientLink, LatestPong, Refusal) {
    use std::net::TcpStream;
    use std::thread;
    use std::time::Duration;

    use tungstenite::client::IntoClientRequest;
    use tungstenite::client_tls_with_config;
    use tungstenite::handshake::HandshakeError;
    use tungstenite::http::StatusCode;
    use tungstenite::stream::MaybeTlsStream;

    use super::carry::{Ended, carry};

    // How long hanging up waits for the last messages to go.
    const LAST_WORDS: Duration = Duration::from_secs(1);
    // How long connecting may take, and then each answer while setting up.
    const SET_UP_WITHIN: Duration = Duration::from_secs(15);

    let (link, wire) = shared::protocol::wired();
    let (to_link, from_link) = wire.into_parts();
    let url = url.to_owned();
    let latest = LatestPong::default();
    let pinger = Pinger::new(latest.clone());
    let refusal = Refusal::default();
    let refused = refusal.clone();
    thread::Builder::new()
        .name("socket".into())
        .spawn(move || {
            let request = match url.as_str().into_client_request() {
                Ok(request) => request,
                Err(error) => {
                    refused.set(format!("{url} is not a server's address: {error}"));
                    return;
                }
            };
            let host = request.uri().host().unwrap_or_default();
            let host = host.trim_matches(['[', ']']).to_owned();
            let secure = request.uri().scheme_str() == Some("wss");
            let port = request
                .uri()
                .port_u16()
                .unwrap_or(if secure { 443 } else { 80 });
            let connector = if secure {
                match super::super::trust::connector(&host, port, key, refused.clone()) {
                    Ok(connector) => Some(connector),
                    Err(error) => {
                        refused.set(error);
                        return;
                    }
                }
            } else {
                bevy::log::warn!("{url} isn't secure: use wss:// unless a VPN protects it");
                None
            };
            let stream = match super::super::reach::reach(&host, port, SET_UP_WITHIN) {
                Ok(stream) => stream,
                Err(error) => {
                    bevy::log::info!("Can't connect to {url}: {error}");
                    return;
                }
            };
            let _ = stream.set_nodelay(true);
            // A server that takes the connection and says nothing more is
            // given up on (and `connect` tries again).
            let _ = stream.set_read_timeout(Some(SET_UP_WITHIN));
            let _ = stream.set_write_timeout(Some(SET_UP_WITHIN));
            let mut socket = match client_tls_with_config(request, stream, None, connector) {
                Ok((socket, _)) => socket,
                Err(HandshakeError::Failure(tungstenite::Error::Http(response)))
                    if response.status() == StatusCode::UPGRADE_REQUIRED =>
                {
                    let body = response.body().as_deref().unwrap_or_default();
                    refused.set(String::from_utf8_lossy(body).trim().to_owned());
                    return;
                }
                Err(error) => {
                    bevy::log::info!("Can't connect to {url}: {error}");
                    return;
                }
            };
            // (Only once it is set up: setting up waits for the server.)
            let tcp = match socket.get_ref() {
                MaybeTlsStream::Plain(stream) => Some(stream),
                MaybeTlsStream::Rustls(stream) => Some(&stream.sock),
                _ => None,
            };
            let Some(Ok(tcp)) = tcp.map(TcpStream::try_clone) else {
                bevy::log::warn!("Can't use the connection to the server");
                return;
            };
            // From here `carry` never waits, and notices silence itself.
            let _ = tcp.set_read_timeout(None);
            let _ = tcp.set_write_timeout(None);
            if let Err(error) = tcp.set_nonblocking(true) {
                bevy::log::warn!("Can't use the connection to the server: {error}");
                return;
            }
            let silence = Silence::new(SILENT_AFTER);
            let ended = carry(&mut socket, &from_link, &to_link, &pinger, silence);
            bevy::log::info!("The connection to the server ended: {ended}");
            if matches!(ended, Ended::HungUp) {
                // What is still waiting goes first, but not for long.
                let _ = tcp.set_nonblocking(false);
                let _ = tcp.set_write_timeout(Some(LAST_WORDS));
                let _ = socket.close(None);
                let _ = socket.flush();
            }
        })
        .expect("the socket thread can start");
    (link, latest, refusal)
}

/// Why a connection must not be tried again, if it mustn't: left here by the
/// socket's thread, for when the link reports it closed.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Debug, Default)]
pub(in crate::connection) struct Refusal(
    pub(super) std::sync::Arc<std::sync::Mutex<Option<String>>>,
);

#[cfg(not(target_arch = "wasm32"))]
impl Refusal {
    pub fn set(&self, reason: String) {
        *self.0.lock().expect("never poisoned") = Some(reason);
    }

    pub fn take(&self) -> Option<String> {
        self.0.lock().expect("never poisoned").take()
    }
}
