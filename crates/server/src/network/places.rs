//! The connections open now, each holding a `Place` until it closes, so that no
//! more are taken than `ConnectionLimits` allows.

use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::http::HeaderMap;
use bevy::prelude::*;

use super::limits::{ConnectionLimits, Network, networks};

/// Places kept over the most in all for this computer's own: a full server
/// still answers its own health checks.
const FOR_THIS_COMPUTER: usize = 16;

/// How often to log that connections are being turned away.
const LOG_EVERY: Duration = Duration::from_secs(60);

/// The connections open now, of every port of a server.
#[derive(Default)]
pub(super) struct Places {
    limits: ConnectionLimits,
    taken: Mutex<Taken>,
}

#[derive(Default)]
struct Taken {
    in_all: usize,
    /// Every connection counted by its address.
    by_network: HashMap<Network, usize>,
    /// Those being played (WebSockets), or whose player the proxy named.
    playing: HashMap<Network, usize>,
    /// When turning one away was last logged.
    logged: Option<Instant>,
}

/// What a place is for, each with its own limit by address.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum For {
    /// A new connection, which counts in all: with this many extra.
    Connection { extra: usize },
    /// Playing over a connection that has a place already.
    Playing,
}

/// A connection's place, given up when dropped.
pub(super) struct Place {
    places: Arc<Places>,
    what: For,
    /// The address it is counted by, if any. Never logged.
    address: Option<IpAddr>,
}

impl Places {
    pub(super) fn new(limits: ConnectionLimits) -> Arc<Self> {
        Arc::new(Self {
            limits,
            taken: Mutex::default(),
        })
    }

    /// How long a connection may take to ask for something.
    pub(super) fn ask_within(&self) -> Duration {
        self.limits.ask_within
    }

    /// How long an answer may wait with none of it being read.
    pub(super) fn read_within(&self) -> Duration {
        self.limits.read_within
    }

    /// A place for a new connection from `peer`; `None` if there isn't one.
    pub(super) fn enter(self: &Arc<Self>, peer: IpAddr) -> Option<Place> {
        let extra = match peer.to_canonical().is_loopback() {
            true => FOR_THIS_COMPUTER,
            false => 0,
        };
        self.take(For::Connection { extra }, self.limits.counted_peer(peer))
    }

    /// A place among those playing for `connection`, counted by its address,
    /// or by the one a proxy says in `headers`; `None` if there isn't one.
    pub(super) fn play(self: &Arc<Self>, connection: &Place, headers: &HeaderMap) -> Option<Place> {
        let address = connection.address;
        let address = address.or_else(|| self.limits.counted_player(headers));
        self.take(For::Playing, address)
    }

    /// How many are taken in all.
    #[cfg(test)]
    pub(super) fn open(&self) -> usize {
        self.taken.lock().expect("never poisoned").in_all
    }

    /// Takes a place, by `address` too if there is one.
    fn take(self: &Arc<Self>, what: For, address: Option<IpAddr>) -> Option<Place> {
        let most = self.limits.in_all;
        let mut taken = self.taken.lock().expect("never poisoned");
        let full = match what {
            For::Connection { extra } => most > 0 && taken.in_all >= most + extra,
            For::Playing => false,
        };
        let counts = taken.counts(what);
        let too_many = address.is_some_and(|address| {
            networks(address).iter().any(|(network, times)| {
                let most = match what {
                    For::Connection { .. } => self.limits.connections_from_one(),
                    For::Playing => self.limits.playing_from_one(*times),
                };
                most.is_some_and(|most| counts.get(network).is_some_and(|open| *open >= most))
            })
        });
        if full || too_many {
            taken.log_turned_away(full, Instant::now());
            return None;
        }
        for (network, _) in address.map(networks).unwrap_or_default() {
            *taken.counts(what).entry(network).or_default() += 1;
        }
        if let For::Connection { .. } = what {
            taken.in_all += 1;
        }
        Some(Place {
            places: self.clone(),
            what,
            address,
        })
    }
}

impl Taken {
    /// How many each network has of what `what` is counted with.
    fn counts(&mut self, what: For) -> &mut HashMap<Network, usize> {
        match what {
            For::Connection { .. } => &mut self.by_network,
            For::Playing => &mut self.playing,
        }
    }

    /// Logs turning a connection away, now and then (never from where).
    fn log_turned_away(&mut self, full: bool, now: Instant) {
        if (self.logged).is_some_and(|last| now.duration_since(last) < LOG_EVERY) {
            return;
        }
        self.logged = Some(now);
        let why = match full {
            true => "as many are open as HOW_CONNECTION_LIMIT allows",
            false => "one address has as many as HOW_ADDRESS_CONNECTION_LIMIT allows",
        };
        warn!("Turning connections away: {why}");
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let mut taken = self.places.taken.lock().expect("never poisoned");
        if let For::Connection { .. } = self.what {
            taken.in_all -= 1;
        }
        let counts = taken.counts(self.what);
        for (network, _) in self.address.map(networks).unwrap_or_default() {
            if let Some(count) = counts.get_mut(&network) {
                *count -= 1;
                if *count == 0 {
                    counts.remove(&network);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
