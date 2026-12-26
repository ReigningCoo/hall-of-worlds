//! How many connections a server takes: in all, and from one address. Both are
//! generous, as many players can share an address (a school, a phone network).
//! One address may have several times as many connections as players, as
//! browsers open several each to download the game.
//! Addresses of a home or office network, and of this computer, only count in
//! all: they may be many players brought in by a router, Docker or a tunnel.
//!
//! Behind a proxy (`HOW_BEHIND_PROXY`) every connection comes from the proxy,
//! so none are counted by where they come from. The proxy can say who each
//! player is in a header; it is only believed there, and only the header the
//! server's host names (`HOW_PROXY_ADDRESS_HEADER`).

use std::env;
use std::net::IpAddr;
use std::time::Duration;

use axum::http::{HeaderMap, HeaderName};

use crate::environment::option_on;

/// The most connections in all, unless told otherwise: under the 1,024 open
/// files many systems allow a program, leaving some for saves.
const IN_ALL: usize = 800;

/// The most playing from one address, unless told otherwise: each has one
/// connection.
const PER_ADDRESS: usize = 100;

/// How many times as many connections one address may have open in all: a
/// browser loading the game has several for a moment, so many people opening
/// it together all get their pages (owner, 2026-12-25; four is Claude's
/// choice). No network has more, however wide (`WIDER`'s `times` go no higher).
const CONNECTIONS_TIMES: usize = 4;

/// How long a connection may take to ask for something: its first request, or
/// another after an answer.
const ASK_WITHIN: Duration = Duration::from_secs(30);

/// The same behind a proxy, which keeps connections open for the next player.
const PROXY_ASKS_WITHIN: Duration = Duration::from_secs(120);

/// How long an answer may wait with none of it being read. Slow connections
/// always take some; one that takes none for this long has gone.
const READ_WITHIN: Duration = Duration::from_secs(60);

/// How many connections a server takes, and how it tells who they are from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectionLimits {
    /// The most in all; 0 for no limit.
    pub in_all: usize,
    /// The most playing from one address; 0 for no limit.
    pub per_address: usize,
    /// Whether connections come through a proxy, so aren't counted by where
    /// they come from.
    pub behind_proxy: bool,
    /// The header the proxy names each player's address in.
    pub address_header: Option<HeaderName>,
    /// How long a connection may take to ask for something.
    pub ask_within: Duration,
    /// How long an answer may wait with none of it being read.
    pub read_within: Duration,
}

impl Default for ConnectionLimits {
    fn default() -> Self {
        Self {
            in_all: IN_ALL,
            per_address: PER_ADDRESS,
            behind_proxy: false,
            address_header: None,
            ask_within: ASK_WITHIN,
            read_within: READ_WITHIN,
        }
    }
}

impl ConnectionLimits {
    /// From `HOW_CONNECTION_LIMIT`, `HOW_ADDRESS_CONNECTION_LIMIT`,
    /// `HOW_BEHIND_PROXY` and `HOW_PROXY_ADDRESS_HEADER`. An `Err` says what is
    /// wrong with them.
    pub fn from_environment() -> Result<Self, String> {
        let number = |name: &str, usual: usize| match env::var(name) {
            Ok(text) => (text.trim().parse()).map_err(|_| {
                format!("{name} is a number of connections, 0 for no limit, not {text:?}")
            }),
            Err(_) => Ok(usual),
        };
        let in_all = number("HOW_CONNECTION_LIMIT", IN_ALL)?;
        let per_address = number("HOW_ADDRESS_CONNECTION_LIMIT", PER_ADDRESS)?;
        let header = env::var("HOW_PROXY_ADDRESS_HEADER").ok();
        let header = header.filter(|name| !name.trim().is_empty());
        let behind_proxy = option_on("HOW_BEHIND_PROXY", false);
        Self::of(in_all, per_address, behind_proxy, header.as_deref())
    }

    fn of(
        in_all: usize,
        per_address: usize,
        behind_proxy: bool,
        header: Option<&str>,
    ) -> Result<Self, String> {
        if header.is_some() && !behind_proxy {
            return Err(
                "HOW_PROXY_ADDRESS_HEADER is only believed from a proxy, so it also needs HOW_BEHIND_PROXY=true"
                    .into(),
            );
        }
        let address_header = header
            .map(|name| {
                HeaderName::try_from(name.trim())
                    .map_err(|_| format!("HOW_PROXY_ADDRESS_HEADER={name} is not a header's name"))
            })
            .transpose()?;
        Ok(Self {
            in_all,
            per_address,
            behind_proxy,
            address_header,
            ask_within: if behind_proxy {
                PROXY_ASKS_WITHIN
            } else {
                ASK_WITHIN
            },
            read_within: READ_WITHIN,
        })
    }

    /// The most playing from a network allowed `times` one address's worth, if
    /// there is a limit.
    pub(super) fn playing_from_one(&self, times: usize) -> Option<usize> {
        (self.per_address > 0).then(|| self.per_address.saturating_mul(times))
    }

    /// The most connections of any sort from one address, or from any network
    /// it is counted in, if there is a limit.
    pub(super) fn connections_from_one(&self) -> Option<usize> {
        self.playing_from_one(CONNECTIONS_TIMES)
    }

    /// The address to count a connection from `peer` by, if any.
    pub(super) fn counted_peer(&self, peer: IpAddr) -> Option<IpAddr> {
        counted(peer).filter(|_| !self.behind_proxy)
    }

    /// The address to count a player by from what the proxy said of them, if
    /// any: the last one in its header, which is the one it added itself.
    pub(super) fn counted_player(&self, headers: &HeaderMap) -> Option<IpAddr> {
        let name = self.address_header.as_ref().filter(|_| self.behind_proxy)?;
        let said = headers.get_all(name).iter().next_back()?.to_str().ok()?;
        counted(said.rsplit(',').next()?.trim().parse().ok()?)
    }
}

/// The networks an IPv6 address is also counted in, by how many of its bits they
/// share, each with how many times one address's players it may have. A
/// provider gives one customer anything from a /64 to a /48, so counting only
/// /64s would give some of them hundreds of addresses' worth.
const WIDER: [(u8, usize); 2] = [(56, 2), (48, 4)];

/// Some addresses whose connections are counted together: those with the first
/// `bits` of `start`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct Network {
    start: IpAddr,
    bits: u8,
}

/// Every network a counted address is in, with how many times one address's
/// players each may have.
pub(super) fn networks(counted: IpAddr) -> Vec<(Network, usize)> {
    match counted {
        IpAddr::V4(_) => vec![(
            Network {
                start: counted,
                bits: 32,
            },
            1,
        )],
        IpAddr::V6(v6) => [(64, 1)]
            .into_iter()
            .chain(WIDER)
            .map(|(bits, times)| {
                let mask = u128::MAX << (128 - u32::from(bits));
                let start = IpAddr::V6((u128::from(v6) & mask).into());
                (Network { start, bits }, times)
            })
            .collect(),
    }
}

/// What connections from an address are counted by: the address, or for IPv6
/// its network of 2^64 (and wider ones: `networks`); `None` for one only
/// counted in all.
fn counted(address: IpAddr) -> Option<IpAddr> {
    match address.to_canonical() {
        IpAddr::V4(v4) => {
            let [a, b, ..] = v4.octets();
            // Shared by a provider's customers or a private network's (100.64/10).
            let shared = a == 100 && (64..128).contains(&b);
            let own = v4.is_loopback() || v4.is_private() || v4.is_link_local() || shared;
            (!own).then_some(v4.into())
        }
        IpAddr::V6(v6) => {
            let own = v6.is_loopback() || v6.is_unique_local() || v6.is_unicast_link_local();
            let network = u128::from(v6) & !u128::from(u64::MAX);
            (!own).then_some(IpAddr::V6(network.into()))
        }
    }
}

#[cfg(test)]
mod tests;
