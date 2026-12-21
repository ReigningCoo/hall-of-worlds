//! The sound banks, loaded at the start: natively every `.sounds.ron` in
//! `sounds/banks/`, the game's first and mods' after in name order; in a
//! browser only the game's. Merged into `Sounds`, with every file they name
//! loaded once sound is on. A bank that can't be read is left out with a
//! warning.

use std::collections::HashMap;

use bevy::asset::LoadState;
use bevy::prelude::*;

use super::bank::{BankFile, merge};
use super::loader::BankAsset;
use crate::common::SoundSwitches;

/// The game's own bank.
const GAME_BANK: &str = "sounds/banks/game.sounds.ron";
/// Where mods put theirs, beside it.
#[cfg(not(target_arch = "wasm32"))]
const BANKS: &str = "sounds/banks";

/// Every key the banks name, in order (the debug menu's Sound Cues panel
/// lists them).
#[derive(Resource, Default, Debug, Clone, PartialEq)]
pub struct SoundKeys(pub Vec<String>);

/// The banks merged, and the files they name as loaded audio.
#[derive(Resource, Default)]
pub(super) struct Sounds {
    pub bank: BankFile,
    pub files: HashMap<String, Handle<AudioSource>>,
}

#[derive(Resource, Default)]
pub(super) enum Loading {
    #[default]
    Idle,
    #[cfg(not(target_arch = "wasm32"))]
    Folder(Handle<bevy::asset::LoadedFolder>),
    Banks(Vec<Handle<BankAsset>>),
    Done,
}

/// Moves the loading on, a step whenever what it waits for is in.
pub(super) fn load_banks(
    mut loading: ResMut<Loading>,
    asset_server: Res<AssetServer>,
    #[cfg(not(target_arch = "wasm32"))] folders: Res<Assets<bevy::asset::LoadedFolder>>,
    banks: Res<Assets<BankAsset>>,
    switches: Res<SoundSwitches>,
    mut sounds: ResMut<Sounds>,
    mut keys: ResMut<SoundKeys>,
) {
    let next = match &*loading {
        Loading::Idle => Some(start(&asset_server)),
        #[cfg(not(target_arch = "wasm32"))]
        Loading::Folder(folder) => match folders.get(folder) {
            Some(folder) => Some(Loading::Banks(banks_in(folder))),
            None if failed(&asset_server, folder.id().untyped()) => {
                warn!("Sound: couldn't list {BANKS}; using the game's bank only");
                Some(Loading::Banks(vec![asset_server.load(GAME_BANK)]))
            }
            None => None,
        },
        Loading::Banks(handles) if all_done(&asset_server, handles) => {
            let read = handles.iter().filter_map(|handle| banks.get(handle));
            sounds.bank = merge(read.map(|asset| asset.0.clone()));
            keys.0 = sounds.bank.sounds.keys().cloned().collect();
            info!("Sound: {} keys in the banks", keys.0.len());
            Some(Loading::Done)
        }
        _ => None,
    };
    if let Some(next) = next {
        *loading = next;
    }
    // The files are loaded only once there is sound to play them.
    if matches!(*loading, Loading::Done) && switches.sound && sounds.files.is_empty() {
        let paths: Vec<String> = sounds
            .bank
            .sounds
            .values()
            .flat_map(|e| e.files.clone())
            .collect();
        for path in paths {
            let handle = asset_server.load(path.clone());
            sounds.files.insert(path, handle);
        }
    }
}

fn start(asset_server: &AssetServer) -> Loading {
    #[cfg(not(target_arch = "wasm32"))]
    return Loading::Folder(asset_server.load_folder(BANKS));
    #[cfg(target_arch = "wasm32")]
    return Loading::Banks(vec![asset_server.load(GAME_BANK)]);
}

/// The banks in the folder: the game's first, the rest by name.
#[cfg(not(target_arch = "wasm32"))]
fn banks_in(folder: &bevy::asset::LoadedFolder) -> Vec<Handle<BankAsset>> {
    let mut found: Vec<(bool, String, Handle<BankAsset>)> = folder
        .handles
        .iter()
        .filter_map(|handle| {
            let path = handle.path()?.to_string();
            let typed = handle.clone().try_typed::<BankAsset>().ok()?;
            Some((!path.ends_with("game.sounds.ron"), path, typed))
        })
        .collect();
    found.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
    found.into_iter().map(|(.., handle)| handle).collect()
}

#[cfg(not(target_arch = "wasm32"))]
fn failed(asset_server: &AssetServer, id: bevy::asset::UntypedAssetId) -> bool {
    matches!(asset_server.load_state(id), LoadState::Failed(_))
}

/// Whether every handle has loaded or failed (warning of those that failed).
fn all_done(asset_server: &AssetServer, handles: &[Handle<BankAsset>]) -> bool {
    let done = handles.iter().all(|handle| {
        let state = asset_server.load_state(handle);
        state.is_loaded() || matches!(state, LoadState::Failed(_))
    });
    if done {
        for handle in handles {
            if let LoadState::Failed(error) = asset_server.load_state(handle) {
                warn!("Sound: left out a bank that couldn't be read: {error}");
            }
        }
    }
    done
}
