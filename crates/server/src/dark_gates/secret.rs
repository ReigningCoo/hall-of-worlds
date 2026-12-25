//! The server's secret seed: random, made once and kept for good in a file of
//! its own. Every planet's dark gates come from it, and the key beyond the
//! Hall, so it is never sent, logged or shown, not even in an error.

use bevy::prelude::*;
use ring::rand::{SecureRandom, SystemRandom};
use shared::rng::Seed;

use crate::storage::{SecretSave, Storage};

/// The server's own seed, made and saved if it has none yet. An error if its
/// file can't be read or understood: another seed would quietly change every
/// planet's dark gate and the key, so a host has to choose that by deleting it.
pub(super) fn server_seed(storage: &Storage) -> Result<Seed, String> {
    if let Some(SecretSave { seed }) = storage.load_secret()? {
        return Ok(Seed::new(seed));
    }
    let seed = new_seed()?;
    storage.save_secret(&SecretSave { seed });
    if storage.saves() {
        info!("Made this server's own secret, for its dark gates");
    }
    Ok(Seed::new(seed))
}

/// Any seed at all, from the system's secure randomness.
pub(super) fn random_seed() -> Result<u64, String> {
    let mut bytes = [0; 8];
    SystemRandom::new()
        .fill(&mut bytes)
        .map_err(|_| "the system can't provide secure random numbers".to_owned())?;
    Ok(u64::from_le_bytes(bytes))
}

#[cfg(not(test))]
use random_seed as new_seed;

/// Tests' servers all have the same, so that the same gates are dark each run.
#[cfg(test)]
fn new_seed() -> Result<u64, String> {
    Ok(0)
}
