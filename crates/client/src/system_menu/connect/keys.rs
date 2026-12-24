//! Which certificate's key a server in Connect must have: the one pasted in for
//! it since Connect opened, or else the one saved with it, however its address
//! is written.

use shared::protocol::ServerAddress;

use crate::common::SavedServer;
use crate::connection::PortAndKey;

/// A certificate's key pasted in, or cleared, for an address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct PastedKey {
    address: ServerAddress,
    /// The address's port, or each one tried when none was typed.
    ports: Vec<u16>,
    key: Option<String>,
}

impl PastedKey {
    /// For the address in `text`; `None` if it isn't one.
    pub(super) fn new(text: &str, key: Option<String>) -> Option<Self> {
        Some(Self {
            address: ServerAddress::parse(text)?,
            ports: ServerAddress::ports_to_try(text),
            key,
        })
    }

    /// Whether it is for this server.
    pub(super) fn is_for(&self, server: &ServerAddress) -> bool {
        self.address.host == server.host && self.ports.contains(&server.port)
    }
}

/// The ports to try for what was typed, in order, each with the key a server
/// there must have, if any. A key kept for one of them counts for the others
/// too, so typing no port never does without it.
pub(super) fn keys_to_try(
    text: &str,
    pasted: Option<&PastedKey>,
    saved: &[SavedServer],
) -> Vec<PortAndKey> {
    let Some(address) = ServerAddress::parse(text) else {
        return Vec::new();
    };
    let own = |port| {
        let server = address.at_port(port);
        match pasted.filter(|pasted| pasted.is_for(&server)) {
            Some(pasted) => pasted.key.clone(),
            None => (saved.iter())
                .filter(|saved| saved.parsed().as_ref() == Some(&server))
                .find_map(|saved| saved.key.clone()),
        }
    };
    let ports = ServerAddress::ports_to_try(text);
    let any = ports.iter().find_map(|&port| own(port));
    let key = |port| own(port).or_else(|| any.clone());
    ports.iter().map(|&port| (port, key(port))).collect()
}

#[cfg(test)]
mod tests;
