//! `client.sounds`: the last cues and what each resolved to, so tests can
//! check the hooks fire without ears. See `docs/context/debug-api.md`.

use bevy::prelude::*;
use serde::Deserialize;
use server::debug_api::{AddDebugMethod, BrpResult, Value, json, params};

use super::library::SoundKeys;
use super::log::SoundLog;
use crate::common::{SmoothPosition, SoundCue};
use crate::player::Player;

pub(super) fn add(app: &mut App) {
    app.add_debug_method("client.sounds", sounds);
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct Params {
    /// Plays this key (as the debug menu's Play does) before answering.
    play: Option<String>,
    /// Plays it as a noise made this many cells from the player (`[x, y]`,
    /// east and south), heard by the hearing rule and marked.
    from_player: Option<[f32; 2]>,
    /// How far that noise carries in the open, in cells (8 if not given).
    cells: Option<f32>,
    /// Forgets the cues kept so far.
    #[serde(default)]
    clear: bool,
}

/// `client.sounds {play?, from_player?, cells?, clear?}`: `keys` (every key the banks name) and
/// `cues` (the last 50, oldest first: `key`, `resolved`, `file`, `channel`,
/// `at`, `gain`, `outcome`). A cue played here is answered by the next call.
fn sounds(
    In(request): In<Option<Value>>,
    mut log: ResMut<SoundLog>,
    keys: Res<SoundKeys>,
    mut cues: MessageWriter<SoundCue>,
    player: Query<&SmoothPosition, With<Player>>,
) -> BrpResult {
    let asked: Params = match request {
        Some(_) => params(request)?,
        None => Params::default(),
    };
    if asked.clear {
        log.0.clear();
    }
    if let Some(key) = asked.play {
        let me = player.single().map(|p| Vec2::new(p.x as f32, p.y as f32));
        let cue = match (asked.from_player, me) {
            (Some([x, y]), Ok(me)) => {
                let at = (me + Vec2::new(x, y)).extend(0.0);
                let units = asked.cells.unwrap_or(8.0) * shared::spot::CELL_SPAN as f32;
                SoundCue::noise(key, at, units.max(0.0) as u32)
            }
            _ => SoundCue::plain(key),
        };
        cues.write(cue);
    }
    Ok(json!({ "keys": keys.0, "cues": log.0 }))
}
