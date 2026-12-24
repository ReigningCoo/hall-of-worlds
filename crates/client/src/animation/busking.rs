//! When a mute swan raises its wings (busking, owner 2026-12-23): at anyone who comes
//! close to it on the water, at anyone near its cygnets on land too, and now and then
//! for no reason. Only for looks, so worked out here from who is in sight.

use bevy::prelude::*;
use shared::creature::CreatureKind;
use shared::livestock::Stage;
use shared::rng::Seed;

use crate::common::{AtStage, CurrentDungeon, MapPosition, Other, Preferences};
use crate::player::Player;

/// How close someone must come, and to one with cygnets by it, in cells.
const CLOSE: i64 = 3;
const CLOSE_TO_YOUNG: i64 = 6;
/// How near its cygnets are to be by it.
const BESIDE: i64 = 5;
/// It may do so at random for this many seconds at a time, so many times in 100.
const SPELL_SECONDS: f32 = 9.0;
const PERCENT: u64 = 10;

/// A grown swan with its wings raised.
#[derive(Component)]
pub(super) struct Busking;

fn apart(a: (i64, i64), b: (i64, i64)) -> i64 {
    (a.0 - b.0).abs().max((a.1 - b.1).abs())
}

/// Whether a swan at `at` raises its wings, by where others and cygnets are.
fn raises(at: (i64, i64), on_water: bool, others: &[(i64, i64)], young: &[(i64, i64)]) -> bool {
    let within = |cells| others.iter().any(|&other| apart(at, other) <= cells);
    let family = young.iter().any(|&cygnet| apart(at, cygnet) <= BESIDE);
    (on_water && within(CLOSE)) || (family && within(CLOSE_TO_YOUNG))
}

/// Whether it does at this moment for no reason.
fn at_random(id: shared::id::Id, seconds: f32) -> bool {
    let spell = (seconds / SPELL_SECONDS) as i64;
    Seed::new(id.0.as_u64_pair().1).at(&[spell]) % 100 < PERCENT
}

type Seen<'a> = (
    Entity,
    &'a Other,
    &'a MapPosition,
    Option<&'a AtStage>,
    Has<Busking>,
);

pub(super) fn mind_busking(
    mut commands: Commands,
    time: Res<Time>,
    preferences: Res<Preferences>,
    dungeon: Res<CurrentDungeon>,
    player: Query<&MapPosition, With<Player>>,
    seen: Query<Seen>,
) {
    let swan = |other: &Other| other.kind == CreatureKind::MuteSwan;
    if !seen.iter().any(|(_, other, ..)| swan(other)) {
        return;
    }
    let cell = |at: &MapPosition| (at.x, at.y);
    let is_young = |stage: Option<&AtStage>| stage.is_some_and(|stage| stage.0 == Stage::Young);
    let mut others: Vec<(i64, i64)> = player.iter().map(cell).collect();
    let mut young = Vec::new();
    for (_, other, at, stage, _) in &seen {
        match swan(other) {
            true if is_young(stage) => young.push(cell(at)),
            true => {}
            false => others.push(cell(at)),
        }
    }
    for (entity, other, at, stage, busking) in &seen {
        if !swan(other) || stage.is_some_and(|stage| stage.0 != Stage::Adult) {
            continue;
        }
        let on_water = dungeon.level.cell(at.x, at.y).is_wet();
        let still = preferences.graphics.reduce_motion;
        let whim = on_water && !still && at_random(other.id, time.elapsed_secs());
        let raised = whim || raises(cell(at), on_water, &others, &young);
        if raised && !busking {
            commands.entity(entity).insert(Busking);
        } else if !raised && busking {
            commands.entity(entity).remove::<Busking>();
        }
    }
}

#[cfg(test)]
mod tests;
