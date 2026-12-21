//! Sound banks as written: a `.sounds.ron` file maps dotted keys to what
//! plays for them. Several banks merge, later ones replacing earlier ones'
//! keys (mods after the game's), and a key with no entry falls back to its
//! parent key.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::common::SoundChannel;

/// One `.sounds.ron` file.
#[derive(Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub(crate) struct BankFile {
    pub sounds: BTreeMap<String, BankEntry>,
}

/// What plays for one key.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub(crate) struct BankEntry {
    /// Its variants, paths in the assets; one picked at random each time.
    pub files: Vec<String>,
    /// How loud, as a linear gain (1 as recorded).
    pub gain: f32,
    /// How far the pitch may stray each time, as a share (0.05: up to 5%
    /// higher or lower).
    pub pitch: f32,
    pub channel: SoundChannel,
    /// Plays round and round while held (`SoundLoop`), rather than once.
    pub looped: bool,
}

impl Default for BankEntry {
    fn default() -> Self {
        Self {
            files: Vec::new(),
            gain: 1.0,
            pitch: 0.0,
            channel: SoundChannel::Effects,
            looped: false,
        }
    }
}

/// Every bank merged: later banks' keys replace earlier ones'.
pub(crate) fn merge(banks: impl IntoIterator<Item = BankFile>) -> BankFile {
    let mut merged = BankFile::default();
    for bank in banks {
        merged.sounds.extend(bank.sounds);
    }
    merged
}

/// The key that has something to play for `key`: itself, else its parents
/// in turn (`combat.hit.cut.metal`, `combat.hit.cut`, `combat.hit`,
/// `combat`); none if none has. An entry with no files counts as nothing.
pub(crate) fn resolve<'a>(bank: &'a BankFile, key: &str) -> Option<(&'a str, &'a BankEntry)> {
    let mut wanted = key;
    loop {
        if let Some((found, entry)) = bank.sounds.get_key_value(wanted)
            && !entry.files.is_empty()
        {
            return Some((found.as_str(), entry));
        }
        wanted = &wanted[..wanted.rfind('.')?];
    }
}
