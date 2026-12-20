//! Developer tools: Saved Areas (`shared::saved_area`, saved areas plan PR
//! 2), static snapshots of a place kept as RON files in the repo's
//! `dev_areas/` (`HOW_DEBUG_AREAS` for another folder). Loaded like a Dev
//! Area (`SiteId::Saved`): read fresh from the file each time, never written
//! back, forgotten when left; saved only by asking to, over an existing file
//! only with `overwrite`. Embedded server only, as it reads and writes files
//! on its own machine.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use shared::mob::{Spawn, chosen_spawns};
use shared::rng::Seed;
use shared::saved_area::SavedArea;
use shared::site::{DevMobs, Site, SiteLevel};

mod answer;
mod capture;
mod capture_wild;
mod enter;
mod folder;
mod mobs;
mod moved;
mod things;

pub(crate) use answer::answer_saved_area;
#[cfg(feature = "debug-api")]
pub(crate) use answer::saved_news;
pub(crate) use capture::capture;
pub(crate) use folder::{folder, list, read, write};

/// The Saved Areas loaded lately, by `key_of` their name: what entering one
/// read from its file, and which mobs were asked for. Kept only so the site
/// can be made again while someone is in it; never saved.
#[derive(Default)]
pub(crate) struct SavedAreas {
    loaded: BTreeMap<u64, Loaded>,
    /// Another folder than `folder()`'s, for tests.
    folder: Option<PathBuf>,
}

struct Loaded {
    area: Arc<SavedArea>,
    mobs: DevMobs,
}

/// The key of a Saved Area named `name`, its `SiteId::Saved`.
pub(crate) fn key_of(name: &str) -> u64 {
    Seed::new(0).derive("saved area").derive(name).value()
}

impl SavedAreas {
    /// Where Saved Areas are kept: `folder()`, or one tests chose.
    pub(crate) fn folder(&self) -> PathBuf {
        self.folder.clone().unwrap_or_else(folder)
    }

    /// Keeps Saved Areas in `folder` instead (tests).
    #[cfg(test)]
    pub(crate) fn use_folder(&mut self, folder: PathBuf) {
        self.folder = Some(folder);
    }

    /// Keeps `area` (checked) to be entered as `key_of` its name.
    fn keep(&mut self, area: Arc<SavedArea>, mobs: DevMobs) -> u64 {
        let key = key_of(&area.name);
        self.loaded.insert(key, Loaded { area, mobs });
        key
    }

    /// The area kept as `key`, if it was loaded.
    pub(crate) fn area(&self, key: u64) -> Option<&Arc<SavedArea>> {
        self.loaded.get(&key).map(|loaded| &loaded.area)
    }

    /// The site of the area kept as `key`.
    pub(crate) fn site(&self, key: u64) -> Option<Site> {
        Site::from_saved(self.area(key)?.clone()).ok()
    }

    /// Who is on level `index` (`level`) of the area kept as `key`, as asked
    /// when it was entered: its file's mobs (numbered in order), none, or
    /// some of a kind rolled as a Dev Area's are.
    pub(crate) fn spawns(&self, key: u64, index: u32, level: &SiteLevel) -> Vec<Spawn> {
        let Some(loaded) = self.loaded.get(&key) else {
            return Vec::new();
        };
        match loaded.mobs {
            DevMobs::Default => mobs::spawns(&loaded.area, index),
            DevMobs::None => Vec::new(),
            DevMobs::Kind { kind, count } => {
                let clear_of: Vec<_> = level.stairs.iter().map(|s| (s.x, s.y)).collect();
                let seed = Seed::new(key)
                    .derive("saved area mobs")
                    .derive(&index.to_string());
                chosen_spawns(seed, kind, count, &level.level, &clear_of)
            }
        }
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod wild_tests;
