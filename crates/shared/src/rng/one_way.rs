//! A seed cut off from the one it came from.

use uuid::Uuid;

use super::Seed;

/// What `one_way` hashes under. Changing it moves every hidden place of the
/// worlds with a secret (`shared::world::WorldSecret`).
const NAMESPACE: Uuid = Uuid::from_u128(0x1b7e_52c9_0d84_4f3a_a6e1_93f5_7c28_d04b);

impl Seed {
    /// A new seed from this one and a number, by a cryptographic hash (SHA-1,
    /// inside a version 5 UUID): knowing it tells nothing of either. `derive`
    /// and `at` are much quicker, but only for what never leaves the server or
    /// was public to begin with.
    pub fn one_way(self, with: u64) -> Self {
        let mut bytes = [0; 16];
        bytes[..8].copy_from_slice(&self.0.to_le_bytes());
        bytes[8..].copy_from_slice(&with.to_le_bytes());
        let hash = Uuid::new_v5(&NAMESPACE, &bytes).as_u128();
        // Both halves, as each has a few bits that are always the same.
        Self((hash >> 64) as u64 ^ hash as u64)
    }
}
