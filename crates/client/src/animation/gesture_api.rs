//! `client.gesture`: acts a cast out on the player's model or everyone's, as
//! if the server had told of each step, for screenshots held with `client.act
//! {hold}` (seconds after the cast began). See `docs/context/debug-api.md`.

use bevy::prelude::*;
use serde::Deserialize;
use server::debug_api::{BrpResult, Value, json, params, refused};
use shared::spell::{Beat, Effect, Where};

use super::action::SpellCast;
use crate::common::Other;
use crate::player::Player;

/// The player or anyone else seen.
type Creature = Or<(With<Player>, With<Other>)>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Params {
    /// The beats by key, in order: wheres (`"missile"`) and effects
    /// (`"fire"`, `"none"` for an effect step with none).
    beats: Vec<String>,
    /// Seconds of wind-up before the first beat, and between beats; a beat
    /// straight after a where comes with it.
    #[serde(default = "lands")]
    lands: f32,
    #[serde(default = "every")]
    every: f32,
    /// Everyone seen, not only the player.
    #[serde(default)]
    all: bool,
}

fn lands() -> f32 {
    0.5
}

fn every() -> f32 {
    1.0
}

/// A beat by its key.
fn beat(key: &str) -> Option<Beat> {
    if key == "none" {
        return Some(Beat::Flourish(None));
    }
    let place = Where::ALL.into_iter().find(|place| place.key() == key);
    let effect = Effect::ALL.into_iter().find(|effect| effect.key() == key);
    place
        .map(Beat::Send)
        .or(effect.map(|effect| Beat::Flourish(Some(effect))))
}

/// `client.gesture {beats, lands?, every?, all?}`: answers how many models
/// were set casting and when each beat resolves, in seconds after it began.
pub(super) fn gesture(
    In(request): In<Option<Value>>,
    time: Res<Time>,
    owners: Query<(Entity, Has<Player>), Creature>,
    mut commands: Commands,
) -> BrpResult {
    let asked: Params = params(request)?;
    let beats: Vec<Beat> = (asked.beats.iter())
        .map(|key| beat(key).ok_or_else(|| format!("no where or effect {key:?}")))
        .collect::<Result<_, _>>()
        .map_err(refused)?;
    let now = time.elapsed_secs();
    let mut cast = SpellCast::new(&beats, now);
    let mut at = asked.lands;
    let mut told = Vec::new();
    for (index, one) in beats.iter().enumerate() {
        let with_where = index > 0 && matches!(beats[index - 1], Beat::Send(_));
        if index > 0 && !(with_where && matches!(one, Beat::Flourish(_))) {
            at += asked.every;
        }
        cast.tell(index, now + at);
        told.push(at);
    }
    cast.end(now + at);
    let mut count = 0;
    for (owner, player) in &owners {
        if asked.all || player {
            commands.entity(owner).try_insert(cast.clone());
            count += 1;
        }
    }
    Ok(json!({ "casting": count, "told": told }))
}
