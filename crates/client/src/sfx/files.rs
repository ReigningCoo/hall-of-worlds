//! The files the banks name: loaded together, then each checked as it comes
//! in. One that is missing, or isn't audio the game can play, is taken out
//! of the banks with a warning, and what was waiting to play it goes: Bevy
//! would keep it waiting for ever, or panic on starting it.

use std::collections::HashMap;
use std::io::Cursor;

use bevy::asset::LoadState;
use bevy::audio::Decodable;
use bevy::prelude::*;

use super::library::Sounds;
use super::loops::LoopVoice;
use super::play::Voice;
use crate::common::asset_file::asset_file;

/// The banks' files by path, as audio.
#[derive(Default)]
pub(super) struct Files {
    audio: HashMap<String, Handle<AudioSource>>,
    /// Those not in yet, so not checked.
    coming: Vec<String>,
}

impl Files {
    pub fn is_empty(&self) -> bool {
        self.audio.is_empty()
    }

    pub fn get(&self, file: &str) -> Option<&Handle<AudioSource>> {
        self.audio.get(file)
    }

    #[cfg(test)]
    pub fn insert_for_test(&mut self, file: &str) {
        self.audio.insert(file.to_owned(), Handle::default());
    }
}

impl Sounds {
    /// Starts loading every file the banks name.
    pub fn load_files(&mut self, asset_server: &AssetServer) {
        let entries = self.bank.sounds.values();
        let mut named: Vec<String> = entries.flat_map(|entry| entry.files.clone()).collect();
        named.sort();
        named.dedup();
        for file in named {
            match asset_file(&file) {
                Ok(path) => {
                    let handle = asset_server.load(path);
                    self.files.audio.insert(file.clone(), handle);
                    self.files.coming.push(file);
                }
                Err(why) => self.leave_out(&file, &why),
            }
        }
    }

    /// Takes a file out of the banks, so a key with others plays those, and
    /// one with none left its parent's.
    pub fn leave_out(&mut self, file: &str, why: &str) {
        warn!("Sound: left out {file:?}: {why}");
        self.files.audio.remove(file);
        for entry in self.bank.sounds.values_mut() {
            entry.files.retain(|named| named != file);
        }
    }
}

/// Whatever plays a sound.
type Playing = Or<(With<Voice>, With<LoopVoice>)>;

/// Checks each file as it comes in, before Bevy starts anything with it (in
/// `PostUpdate`).
pub(super) fn check_files(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    audio: Option<Res<Assets<AudioSource>>>,
    mut sounds: ResMut<Sounds>,
    voices: Query<(Entity, &AudioPlayer), Playing>,
) {
    let Some(audio) = audio.filter(|_| !sounds.files.coming.is_empty()) else {
        return;
    };
    let (mut coming, mut bad) = (Vec::new(), Vec::new());
    for file in std::mem::take(&mut sounds.files.coming) {
        let Some(handle) = sounds.files.get(&file) else {
            continue;
        };
        if let LoadState::Failed(error) = asset_server.load_state(handle) {
            bad.push((file, error.to_string()));
        } else if let Some(source) = audio.get(handle) {
            if let Err(why) = plays(source) {
                bad.push((file, why));
            }
        } else {
            coming.push(file);
        }
    }
    sounds.files.coming = coming;
    for (file, why) in bad {
        let waiting = sounds.files.get(&file).cloned();
        for (voice, player) in &voices {
            if Some(&player.0) == waiting.as_ref() {
                commands.entity(voice).try_despawn();
            }
        }
        sounds.leave_out(&file, &why);
    }
}

/// Whether Bevy could play a file: opens it as Bevy does (`Decodable`), which
/// panics on what this gives as an error.
pub(super) fn plays(source: &AudioSource) -> Result<(), String> {
    type Decoder = <AudioSource as Decodable>::Decoder;
    match Decoder::new(Cursor::new(source.clone())) {
        Ok(_) => Ok(()),
        Err(error) => Err(error.to_string()),
    }
}

#[cfg(test)]
mod tests;
