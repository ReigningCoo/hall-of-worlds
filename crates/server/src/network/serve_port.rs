//! Serving one port: each connection taken if there is a place for it
//! (`places`), made secure on the secure port, and answered by the routes. One
//! that is slow to do either is closed, and holds up nobody else meanwhile.

use std::net::{SocketAddr, TcpListener};
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::extract::ConnectInfo;
use bevy::prelude::*;
use hyper::body::Incoming;
use hyper::service::Service;
use hyper_util::rt::{TokioIo, TokioTimer};
use hyper_util::service::TowerToHyperService;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio_rustls::TlsAcceptor;

mod patient;

use patient::Patient;

use super::places::{Place, Places};
use super::{CHECK_FILES_EVERY, HANDSHAKE_LIMIT};
use crate::lets_encrypt::is_domain_check;
use crate::tls::Certificates;

/// Serves `routes` on a port for as long as the runtime runs, over TLS with an
/// `acceptor`. Each request says who asked (`ConnectInfo<SocketAddr>`) and
/// carries its connection's place (`Arc<Place>`).
pub(super) async fn serve_port(
    listener: TcpListener,
    acceptor: Option<TlsAcceptor>,
    routes: Router,
    places: Arc<Places>,
) {
    listener.set_nonblocking(true).expect("can be non-blocking");
    let listener = tokio::net::TcpListener::from_std(listener).expect("a tokio listener");
    loop {
        let (stream, peer) = match listener.accept().await {
            Ok(accepted) => accepted,
            // Out of file handles, say: try again shortly.
            Err(error) => {
                warn!("Can't accept a connection: {error}");
                tokio::time::sleep(Duration::from_millis(100)).await;
                continue;
            }
        };
        let Some(place) = places.enter(peer.ip()) else {
            continue;
        };
        // Small messages go at once, rather than waiting to join a bigger one.
        let _ = stream.set_nodelay(true);
        let connection = Connection {
            peer,
            place: Arc::new(place),
            ask_within: places.ask_within(),
            read_within: places.read_within(),
        };
        let routes = routes.clone();
        let acceptor = acceptor.clone();
        tokio::spawn(async move {
            let Some(acceptor) = acceptor else {
                return connection.answer(stream, routes).await;
            };
            if let Some(stream) = secured(acceptor, stream).await {
                connection.answer(stream, routes).await;
            }
        });
    }
}

/// The stream made secure, or `None` if it couldn't be in time, or was only
/// Let's Encrypt's check of the domain.
async fn secured(
    acceptor: TlsAcceptor,
    stream: tokio::net::TcpStream,
) -> Option<tokio_rustls::server::TlsStream<tokio::net::TcpStream>> {
    match tokio::time::timeout(HANDSHAKE_LIMIT, acceptor.accept(stream)).await {
        Ok(Ok(stream)) => (!is_domain_check(stream.get_ref().1.alpn_protocol())).then_some(stream),
        Ok(Err(error)) => {
            debug!("A secure connection failed: {error}");
            None
        }
        Err(_) => {
            debug!("A secure connection took too long to set up");
            None
        }
    }
}

/// A connection taken: from whom, and its place.
struct Connection {
    peer: SocketAddr,
    place: Arc<Place>,
    ask_within: Duration,
    read_within: Duration,
}

impl Connection {
    /// Answers its requests until it closes, takes too long to ask, stops
    /// reading the answer, or becomes a WebSocket (which keeps the place: `socket::upgrade`).
    async fn answer<S>(self, stream: S, routes: Router)
    where
        S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
    {
        let stream = Patient::new(stream, self.read_within);
        let routes = TowerToHyperService::new(routes);
        let (peer, place) = (self.peer, self.place);
        let answering =
            hyper::service::service_fn(move |mut request: axum::http::Request<Incoming>| {
                request.extensions_mut().insert(ConnectInfo(peer));
                request.extensions_mut().insert(place.clone());
                routes.call(request)
            });
        let served = hyper::server::conn::http1::Builder::new()
            .timer(TokioTimer::new())
            .header_read_timeout(self.ask_within)
            .serve_connection(TokioIo::new(stream), answering)
            .with_upgrades()
            .await;
        if let Err(error) = served {
            debug!("A connection ended: {error}");
        }
    }
}

/// The secure port's side of TLS, with its certificates kept up to date: from
/// Let's Encrypt if `ask_lets_encrypt`, and checked for files replaced.
pub(super) fn keep_certificates(
    certificates: &Arc<Certificates>,
    ask_lets_encrypt: bool,
) -> TlsAcceptor {
    if let Some(issuing) = certificates.issuing().filter(|_| ask_lets_encrypt) {
        tokio::spawn(issuing.run());
    }
    if certificates.watches_files() {
        let certificates = certificates.clone();
        tokio::spawn(async move {
            let mut check = tokio::time::interval(CHECK_FILES_EVERY);
            loop {
                check.tick().await;
                certificates.reload_if_changed();
            }
        });
    }
    TlsAcceptor::from(Arc::new(certificates.server_config()))
}
