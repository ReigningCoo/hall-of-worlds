//! `client.sounds`: the last cues and what each resolved to, so tests can
//! check the hooks fire without ears. See `docs/context/debug-api.md`.

use bevy::prelude::*;
use serde::Deserialize;
use server::debug_api::{AddDebugMethod, BrpResult, Value, json, params};

use super::library::SoundKeys;
use super::log::SoundLog;
use crate::common::SoundCue;

pub(super) fn add(app: &mut App) {
    app.add_debug_method("client.sounds", sounds);
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct Params {
    /// Plays this key (as the debug menu's Play does) before answering.
    play: Option<String>,
    /// Forgets the cues kept so far.
    #[serde(default)]
    clear: bool,
}

/// `client.sounds {play?, clear?}`: `keys` (every key the banks name) and
/// `cues` (the last 50, oldest first: `key`, `resolved`, `file`, `channel`,
/// `at`, `gain`, `outcome`). A cue played here is answered by the next call.
fn sounds(
    In(request): In<Option<Value>>,
    mut log: ResMut<SoundLog>,
    keys: Res<SoundKeys>,
    mut cues: MessageWriter<SoundCue>,
) -> BrpResult {
    let asked: Params = match request {
        Some(_) => params(request)?,
        None => Params::default(),
    };
    if asked.clear {
        log.0.clear();
    }
    if let Some(key) = asked.play {
        cues.write(SoundCue::plain(key));
    }
    Ok(json!({ "keys": keys.0, "cues": log.0 }))
}
