//! The world's background (sound effects plan PR 4), as loops on the
//! Ambience channel: rain while it falls on the level (`CurrentDungeon`'s
//! weather), wind out on a planet's levels, both quieter under a roof; and
//! each lit campfire and hearth near the player crackling where it burns.

use std::collections::HashMap;

use bevy::prelude::*;
use shared::protocol::LevelKind;

use super::loops::SoundLoop;
use crate::common::{Benches, CurrentDungeon, GameView, SpotPosition};
use crate::player::Player;

/// Fires further than this from the player, in cells, aren't played.
const FIRE_CELLS: i64 = 12;
/// How loud rain and wind are under a roof, as a share.
const UNDER_ROOF: f32 = 0.35;
/// How loud wind is with nothing falling, as a share.
const CALM_WIND: f32 = 0.5;

/// The weather's loops: which is which.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Weather {
    Rain,
    Wind,
}

/// A fire's loop, by the cell it burns in.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Fire((i64, i64));

/// How loud rain and wind should be now, if at all: `planet` on a planet's
/// level (not the Hall or The Way Inn), `outside` with the player under the
/// sky, `falling` while rain falls there.
pub(super) fn weather_gains(planet: bool, outside: bool, falling: bool) -> [Option<f32>; 2] {
    if !planet {
        return [None, None];
    }
    let roof = if outside { 1.0 } else { UNDER_ROOF };
    let rain = falling.then_some(roof);
    let wind = if falling { 1.0 } else { CALM_WIND } * roof;
    [rain, Some(wind)]
}

/// The fires to play: lit campfires and hearths within `FIRE_CELLS` of
/// `player`, by cell, each with its key.
pub(super) fn fires_near(
    campfires: impl Iterator<Item = ((i64, i64), u8)>,
    hearths: impl Iterator<Item = (i64, i64)>,
    player: (i64, i64),
) -> HashMap<(i64, i64), &'static str> {
    let near = |at: &(i64, i64)| {
        (at.0 - player.0).abs() <= FIRE_CELLS && (at.1 - player.1).abs() <= FIRE_CELLS
    };
    let campfires =
        (campfires.filter(|(_, pieces)| *pieces > 0)).map(|(at, _)| (at, "fire.campfire"));
    let hearths = hearths.map(|at| (at, "fire.hearth"));
    campfires
        .chain(hearths)
        .filter(|(at, _)| near(at))
        .collect()
}

/// Keeps rain's and wind's loops to the weather where the player is.
pub(super) fn weather_loops(
    mut commands: Commands,
    view: Res<State<GameView>>,
    dungeon: Res<CurrentDungeon>,
    player: Query<&SpotPosition, With<Player>>,
    mut playing: Query<(Entity, &Weather, &mut SoundLoop)>,
) {
    let at = player.single().ok().map(|at| at.0.cell());
    let planet = (dungeon.info.as_ref())
        .is_some_and(|info| matches!(info.kind, LevelKind::Poi(_) | LevelKind::Wilderness));
    let gains = match (at, *view.get() == GameView::Dungeon) {
        (Some(at), true) => {
            let outside = dungeon.level.cell(at.0, at.1).is_outside();
            weather_gains(planet, outside, dungeon.weather.precipitates)
        }
        _ => [None, None],
    };
    for (kind, gain) in [Weather::Rain, Weather::Wind].into_iter().zip(gains) {
        let found = playing.iter_mut().find(|(_, which, _)| **which == kind);
        match (found, gain) {
            (Some((entity, ..)), None) => commands.entity(entity).despawn(),
            // Changing it starts it again, so only when it changes.
            (Some((.., mut held)), Some(gain)) if held.gain != gain => held.gain = gain,
            (None, Some(gain)) => {
                let key = match kind {
                    Weather::Rain => "weather.rain",
                    Weather::Wind => "weather.wind",
                };
                let held = SoundLoop {
                    key: key.to_owned(),
                    at: None,
                    gain,
                };
                commands.spawn((held, kind));
            }
            _ => {}
        }
    }
}

/// Keeps a loop on every lit fire near the player.
pub(super) fn fire_loops(
    mut commands: Commands,
    view: Res<State<GameView>>,
    (dungeon, benches): (Res<CurrentDungeon>, Res<Benches>),
    player: Query<&SpotPosition, With<Player>>,
    playing: Query<(Entity, &Fire)>,
) {
    let at = player.single().ok().map(|at| at.0.cell());
    let wanted = match at.filter(|_| *view.get() == GameView::Dungeon) {
        Some(at) => fires_near(dungeon.level.campfires(), benches.1.iter().copied(), at),
        None => HashMap::new(),
    };
    for (entity, Fire(at)) in &playing {
        if !wanted.contains_key(at) {
            commands.entity(entity).despawn();
        }
    }
    for (at, key) in wanted {
        if playing.iter().any(|(_, fire)| fire.0 == at) {
            continue;
        }
        let held = SoundLoop {
            key: key.to_owned(),
            at: Some(Vec3::new(at.0 as f32, at.1 as f32, 0.0)),
            gain: 1.0,
        };
        commands.spawn((held, Fire(at)));
    }
}
