//! The connections open now, each holding a `Place` until it closes, so that no
//! more are taken than `ConnectionLimits` allows.

use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::http::HeaderMap;
use bevy::prelude::*;

use super::limits::ConnectionLimits;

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
    by_address: HashMap<IpAddr, usize>,
    /// When turning one away was last logged.
    logged: Option<Instant>,
}

/// A connection's place, given up when dropped.
pub(super) struct Place {
    places: Arc<Places>,
    /// Whether it counts in all (not only by its address).
    in_all: bool,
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

    /// A place for a new connection from `peer`; `None` if there isn't one.
    pub(super) fn enter(self: &Arc<Self>, peer: IpAddr) -> Option<Place> {
        let extra = match peer.to_canonical().is_loopback() {
            true => FOR_THIS_COMPUTER,
            false => 0,
        };
        self.take(Some(extra), self.limits.counted_peer(peer))
    }

    /// A place by address for a player the proxy says is there, whose
    /// connection has one in all already; `None` if there isn't one.
    pub(super) fn enter_by_proxy(self: &Arc<Self>, headers: &HeaderMap) -> Option<Place> {
        self.take(None, self.limits.counted_player(headers))
    }

    /// Takes a place: in all (with this many extra), and by address.
    fn take(self: &Arc<Self>, in_all: Option<usize>, address: Option<IpAddr>) -> Option<Place> {
        let ConnectionLimits {
            in_all: most,
            per_address,
            ..
        } = self.limits;
        let mut taken = self.taken.lock().expect("never poisoned");
        let from_there = address.and_then(|at| taken.by_address.get(&at));
        let from_there = from_there.copied().unwrap_or(0);
        let full = in_all.is_some_and(|extra| most > 0 && taken.in_all >= most + extra);
        if full || (per_address > 0 && from_there >= per_address) {
            taken.log_turned_away(full, Instant::now());
            return None;
        }
        taken.in_all += usize::from(in_all.is_some());
        if let Some(address) = address {
            taken.by_address.insert(address, from_there + 1);
        }
        Some(Place {
            places: self.clone(),
            in_all: in_all.is_some(),
            address,
        })
    }
}

impl Taken {
    /// Logs turning a connection away, now and then (never from where).
    fn log_turned_away(&mut self, full: bool, now: Instant) {
        if (self.logged).is_some_and(|last| now.duration_since(last) < LOG_EVERY) {
            return;
        }
        self.logged = Some(now);
        let why = match full {
            true => "as many are open as HOW_CONNECTION_LIMIT allows",
            false => "one address has as many open as HOW_ADDRESS_CONNECTION_LIMIT allows",
        };
        warn!("Turning connections away: {why}");
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let mut taken = self.places.taken.lock().expect("never poisoned");
        taken.in_all -= usize::from(self.in_all);
        if let Some(address) = self.address
            && let Some(count) = taken.by_address.get_mut(&address)
        {
            *count -= 1;
            if *count == 0 {
                taken.by_address.remove(&address);
            }
        }
    }
}

#[cfg(test)]
mod tests;
