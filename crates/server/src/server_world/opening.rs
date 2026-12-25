//! Opening a world: whether its save can be used, and a new one's secret.

use shared::world::{PoisSeed, WORLD_MAP_VERSION, WorldSecret, WorldSeed};

use super::ServerWorld;
use crate::storage::{SAVE_FORMAT, Storage, WorldSave};

/// The world saved in `storage`, if any. An error if it can't be read, isn't
/// `seed`'s, or was made by a newer server.
pub(super) fn saved_world(storage: &Storage, seed: WorldSeed) -> Result<Option<WorldSave>, String> {
    let Some(save) = storage.load_world()? else {
        return Ok(None);
    };
    if save.format > SAVE_FORMAT {
        return Err(format!(
            "it was saved in format {}; this server reads up to {SAVE_FORMAT}",
            save.format
        ));
    }
    if save.seed != seed {
        return Err("its saved seed isn't the one asked for".into());
    }
    // Worlds before 5 (generators rolled per world) were wiped with
    // the saves (`OLDEST_SAVE_FORMAT`). 6 only added oases, 7 only
    // moved the World Gates (8): older worlds carry on.
    if !(5..=WORLD_MAP_VERSION).contains(&save.world_map_version) {
        return Err(format!(
            "it was made with world map version {}; this server has {WORLD_MAP_VERSION}",
            save.world_map_version
        ));
    }
    Ok(Some(save))
}

/// What hides a world's places, beside its seed: as `saved`, and only a new
/// world gets a secret. One from before there were any never does, as every
/// place in it would move. Nor does one that is never saved, which would be
/// another world each time it was opened.
pub(super) fn secret_of(
    saved: Option<&WorldSave>,
    storage: &Storage,
) -> Result<Option<WorldSecret>, String> {
    match saved {
        Some(save) => Ok(save.secret),
        None if storage.saves() => Ok(Some(WorldSecret::new(new_secret()?))),
        None => Ok(None),
    }
}

#[cfg(not(test))]
use crate::dark_gates::random_seed as new_secret;

/// Tests' worlds all have the same, so that their places are the same each run.
#[cfg(test)]
fn new_secret() -> Result<u64, String> {
    Ok(tests::SECRET)
}

impl ServerWorld {
    /// The secret seed its pois and what is in them come from.
    pub(crate) fn pois_seed(&self) -> PoisSeed {
        self.seed.pois(self.secret)
    }
}

#[cfg(test)]
mod tests;
