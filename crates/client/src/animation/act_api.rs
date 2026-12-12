//! `client.act`: acts an ability out on the player's model or everyone's, as if
//! the server had told of it, and can hold every action at one moment (for
//! screenshots of wind-up, strike and recovery). See `docs/context/debug-api.md`.

use bevy::prelude::*;
use serde::Deserialize;
use server::debug_api::{BrpResult, Value, json, params};
use shared::ability::Ability;
use shared::protocol::Busy;

use super::Frozen;
use super::action::{Activity, Doing};
use crate::common::{Acting, Other};
use crate::player::Player;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Params {
    /// The ability acted out, by its saved name (`"Attack"`, `"Kick"`,
    /// `"Defend"`, `"Bash"`, `"RangedAttack"`); none to only set `hold`.
    ability: Option<Ability>,
    /// Or something busy at outside abilities, as the server tells it
    /// (`"Pick"`, `"Butcher"`, `"Eat"`, `"Drink"`, `"SetDown"`, `"PickUp"`), until
    /// `ready`.
    busy: Option<Busy>,
    /// Seconds until it lands, and until they can act again.
    #[serde(default = "lands")]
    lands: f32,
    #[serde(default = "ready")]
    ready: f32,
    /// Which blow in a row it is (two weapons take turns, beasts' weapons too).
    #[serde(default)]
    nth: u32,
    /// Following straight on from the same ability (begins already raised).
    #[serde(default)]
    chained: bool,
    /// Everyone seen, not only the player.
    #[serde(default)]
    all: bool,
    /// Hold every action this many seconds after it began; none to let them run.
    hold: Option<f32>,
}

/// The player or anyone else seen.
type Creature = Or<(With<Player>, With<Other>)>;

fn lands() -> f32 {
    0.5
}

fn ready() -> f32 {
    1.2
}

/// `client.act {ability?, busy?, lands?, ready?, nth?, chained?, all?, hold?}`: answers how many
/// models were set acting, and everyone acting already (`seen`: the player as
/// `null`, others by id, each with the ability and blows in a row).
pub(super) fn act(
    In(request): In<Option<Value>>,
    time: Res<Time>,
    mut frozen: ResMut<Frozen>,
    owners: Query<(Entity, Has<Player>), Creature>,
    acting: Query<(&Acting, Option<&Other>)>,
    mut commands: Commands,
) -> BrpResult {
    let asked: Params = params(request)?;
    let seen: Vec<Value> = (acting.iter())
        .map(|(acting, other)| {
            json!({
                "id": other.map(|other| other.id.to_string()),
                "ability": format!("{:?}", acting.ability),
                "nth": acting.nth,
            })
        })
        .collect();
    frozen.act = asked.hold;
    let mut count = 0;
    if let Some(ability) = asked.ability {
        let now = time.elapsed_secs();
        for (owner, player) in &owners {
            if !asked.all && !player {
                continue;
            }
            commands.entity(owner).try_insert(Acting {
                ability,
                started: now,
                lands: now + asked.lands,
                ready: now + asked.ready.max(asked.lands),
                nth: asked.nth,
                chained: asked.chained,
            });
            count += 1;
        }
    }
    if let Some(busy) = asked.busy {
        let now = time.elapsed_secs();
        for (owner, player) in &owners {
            if asked.all || player {
                commands.entity(owner).try_insert(Doing {
                    activity: Activity::of_busy(busy),
                    started: now,
                    until: now + asked.ready,
                });
                count += 1;
            }
        }
    }
    Ok(json!({ "acting": count, "hold": asked.hold, "seen": seen }))
}
