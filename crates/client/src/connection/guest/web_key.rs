//! What a server's guest token is kept under in a browser.

use shared::protocol::SOCKET_PATH;

/// The page's own server's key. Older builds kept one token here for every
/// server; the page's own still has it, so its guests stay who they are.
pub(super) const HOME: &str = "hall-of-worlds-guest-token";

/// The key of the server whose socket is at `url`, for a page whose own
/// server's is at `home`: the same server is the same key, whichever way its
/// address was written.
pub(super) fn key(url: &str, home: &str) -> String {
    let server = host_and_port(url);
    if server == host_and_port(home) {
        HOME.to_owned()
    } else {
        format!("{HOME} {server}")
    }
}

/// `host:port` of a socket's URL, with the port its scheme means if it has none.
fn host_and_port(url: &str) -> String {
    let (scheme, rest) = url.split_once("://").unwrap_or(("wss", url));
    let server = rest.split('/').next().unwrap_or(rest).to_lowercase();
    // An IPv6 address has colons of its own, in brackets.
    let after_host = server.rsplit(']').next().unwrap_or(&server);
    if after_host.contains(':') {
        return server;
    }
    let port = if scheme == "ws" { 80 } else { 443 };
    format!("{server}:{port}")
}

/// The URL of the socket of a page's own server, from the page's `protocol`
/// (`https:`) and `host` (with any port).
pub(super) fn home_url(protocol: &str, host: &str) -> String {
    let scheme = if protocol == "https:" { "wss" } else { "ws" };
    format!("{scheme}://{host}{SOCKET_PATH}")
}

#[cfg(test)]
mod tests;
