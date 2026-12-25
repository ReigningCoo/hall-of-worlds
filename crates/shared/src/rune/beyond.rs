//! The key to what lies beyond the Hall, and trying one.

use serde::{Deserialize, Serialize};

use super::KnownRunes;
use crate::hall::RUNES;
use crate::rng::Seed;

/// Runes in the key: one more than a gate's code, so it is never one.
pub const BEYOND_LENGTH: usize = 8;

/// A server's key: 8 different runes (owner). Kept on the server until a
/// character can dial it, so it has no way to be sent by accident.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct BeyondKey(pub [u8; BEYOND_LENGTH]);

/// Never its runes, so that no log or error gives them away.
impl core::fmt::Debug for BeyondKey {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("BeyondKey(secret)")
    }
}

impl BeyondKey {
    /// From the server's own seed, which must be kept secret and never change.
    pub fn new(server: Seed) -> Self {
        let mut rng = server.derive("beyond the Hall").rng();
        let mut runes: [u8; RUNES.len()] = core::array::from_fn(|rune| rune as u8);
        // Shuffled only as far as the key goes, so no rune comes twice.
        for i in 0..BEYOND_LENGTH {
            let from = rng.range_u64(i as u64, runes.len() as u64) as usize;
            runes.swap(i, from);
        }
        Self(core::array::from_fn(|i| runes[i]))
    }

    /// Whether a character who knows these runes can dial it: all 8 of its own
    /// (owner).
    pub fn can_be_dialled(self, known: KnownRunes) -> bool {
        self.0.iter().all(|&rune| known.knows(rune))
    }

    /// Whether these runes are it: all of them or not, never how nearly.
    pub fn is(self, tried: TriedKey) -> bool {
        self.0 == tried.0
    }
}

/// Eight runes a player puts on the Astrolabe, perhaps the key.
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TriedKey(pub [u8; BEYOND_LENGTH]);

/// Never its runes: they may be the key's.
impl core::fmt::Debug for TriedKey {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("TriedKey(secret)")
    }
}

impl TriedKey {
    /// Whether a character who knows these runes may try it: each known, and
    /// none twice.
    pub fn can_be_tried(self, known: KnownRunes) -> bool {
        let runes = &self.0;
        let once = |at: usize| !runes[..at].contains(&runes[at]);
        (0..runes.len()).all(|at| known.knows(runes[at]) && once(at))
    }
}
