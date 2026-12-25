//! What a world's hidden places are placed by: its seed, and the secret the
//! server gave it when it was new.

use std::fmt;

use serde::de::Error;
use serde::{Deserialize, Deserializer, Serialize};

use crate::rng::Seed;

/// A random number a server gives each new world, so that the same seed hides
/// its places differently on every server. Only ever in the world's save: never
/// send, log or show it.
#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct WorldSecret(u64);

impl WorldSecret {
    /// `value` must be random, from a secure source.
    pub const fn new(value: u64) -> Self {
        Self(value)
    }
}

/// Never its number.
impl fmt::Debug for WorldSecret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WorldSecret(secret)")
    }
}

/// As a plain number. What was there instead stays out of the error.
impl<'de> Deserialize<'de> for WorldSecret {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        u64::deserialize(deserializer)
            .map(Self)
            .map_err(|_| D::Error::custom("the world's secret isn't a number it could be"))
    }
}

/// The secret seed a world's pois, and all that is in them, come from
/// (`WorldSeed::pois`). A plain `Seed` turns into one with no secret in it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct PoisSeed {
    pub(crate) seed: Seed,
    /// Whether the world has a secret. Those from before there were any keep
    /// every place as it was, so nothing about them may be hashed differently.
    pub(crate) guarded: bool,
}

impl PoisSeed {
    pub(super) fn new(open: Seed, secret: Option<WorldSecret>) -> Self {
        Self {
            seed: secret.map_or(open, |secret| open.one_way(secret.0)),
            guarded: secret.is_some(),
        }
    }

    /// The seed for one purpose, for what isn't in a poi.
    pub fn derive(self, purpose: &str) -> Seed {
        self.apart(self.seed.derive(purpose))
    }

    /// `seed`, made from this one, cut off from it: for one whose results
    /// clients see, or are sent. Unchanged in a world with no secret.
    pub fn apart(self, seed: Seed) -> Seed {
        match self.guarded {
            true => seed.one_way(0),
            false => seed,
        }
    }
}

impl From<Seed> for PoisSeed {
    fn from(seed: Seed) -> Self {
        Self::new(seed, None)
    }
}

/// Never the seed.
impl fmt::Debug for PoisSeed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PoisSeed(secret)")
    }
}
