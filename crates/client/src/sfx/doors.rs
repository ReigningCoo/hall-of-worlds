//! Doors opening, closing and breaking (sound effects plan PR 4): each time
//! the level's doors change (`CurrentDungeon`), a door whose swing changed
//! since last seen plays `door.open`, `door.close` or `door.break` where it
//! hangs. Doors first seen, and every door of a level just entered, make no
//! sound. A door that stays shut is `news`' (`DoorRefused`).

use std::collections::BTreeMap;

use bevy::prelude::*;
use shared::door::Swing;

use crate::common::{CurrentDungeon, SoundCue};

/// The doors as last seen, and the level they hang on (its index and
/// rectangle).
#[derive(Resource, Default)]
pub(super) struct SeenDoors {
    level: Option<(u32, (i64, i64, i64, i64))>,
    swings: BTreeMap<(i64, i64), Swing>,
}

/// The key a door going from `was` to `now` plays by, if any.
pub(super) fn door_key(was: Swing, now: Swing) -> Option<&'static str> {
    match (was, now) {
        (was, now) if was == now => None,
        (_, Swing::Broken(_)) => Some("door.break"),
        (_, Swing::Closed) => Some("door.close"),
        (_, Swing::Open(_)) => Some("door.open"),
    }
}

/// Plays doors that changed on the level.
pub(super) fn door_sounds(
    dungeon: Res<CurrentDungeon>,
    mut seen: ResMut<SeenDoors>,
    mut cues: MessageWriter<SoundCue>,
) {
    if !dungeon.is_changed() {
        return;
    }
    let key = (dungeon.info.as_ref()).map(|info| (info.index, dungeon.level.bounds()));
    if key != seen.level {
        // Another level: everything as it hangs, quietly.
        seen.level = key;
        seen.swings = dungeon.level.swings().collect();
        return;
    }
    for (at, now) in dungeon.level.swings() {
        let Some(was) = seen.swings.insert(at, now) else {
            continue;
        };
        if let Some(key) = door_key(was, now) {
            cues.write(SoundCue::at(key, Vec3::new(at.0 as f32, at.1 as f32, 0.0)));
        }
    }
}
