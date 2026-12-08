//! Keeps `common::Acting` on whoever begins an ability in sight, from the
//! server's `AbilityStarted` (the player's own and, animation plan PR 3,
//! everyone's), ending it early when it is called off.

use bevy::prelude::*;
use shared::ability::Ability;
use shared::combat::GUARD_SECONDS;
use shared::energy::ACTION_TICKS_PER_SECOND;
use shared::id::Id;
use shared::protocol::{Landed, ServerMessage};

use crate::common::{Acting, Other};
use crate::connection::FromServer;
use crate::player::Player;

/// Seconds after one shot's ready that the next still follows straight on.
const CHAIN: f32 = 0.4;

/// Action ticks as seconds.
fn seconds(ticks: u32) -> f32 {
    (f64::from(ticks) / ACTION_TICKS_PER_SECOND) as f32
}

/// Whether one use of it straight after another goes on without lowering:
/// shots and activities (an axe's blows).
fn repeats(ability: Ability) -> bool {
    ability == Ability::RangedAttack || super::Activity::of_ability(ability).is_some()
}

pub(in crate::animation) fn take_acting(
    mut commands: Commands,
    mut from_server: MessageReader<FromServer>,
    time: Res<Time>,
    player: Query<(Entity, Option<&Acting>), With<Player>>,
    others: Query<(Entity, &Other, Option<&Acting>)>,
) {
    let now = time.elapsed_secs();
    let find = |who: Option<Id>| match who {
        None => player
            .single()
            .ok()
            .map(|(entity, acting)| (entity, acting.copied())),
        Some(id) => (others.iter())
            .find(|(_, other, _)| other.id == id)
            .map(|(entity, _, acting)| (entity, acting.copied())),
    };
    for FromServer(message) in from_server.read() {
        match *message {
            ServerMessage::AbilityStarted {
                who,
                ability,
                lands_in,
                ready_in,
                ..
            } => {
                let Some((entity, was)) = find(who) else {
                    continue;
                };
                let lands = now + seconds(lands_in);
                let mut ready = now + seconds(ready_in);
                // The guard stays up as long as it lasts.
                if ability == Ability::Defend {
                    ready = ready.max(now + GUARD_SECONDS as f32);
                }
                let acting = Acting {
                    ability,
                    started: now,
                    lands,
                    ready: ready.max(lands),
                    nth: was.map_or(0, |was| was.nth + 1),
                    // Shot after shot, the weapon stays up between them.
                    chained: was.is_some_and(|was| {
                        was.ability == ability && repeats(ability) && now < was.ready + CHAIN
                    }),
                };
                commands.entity(entity).try_insert(acting);
            }
            ServerMessage::AbilityLanded {
                who,
                landed: Landed::Cancelled,
                ..
            } => {
                if let Some((entity, Some(mut acting))) = find(who) {
                    acting.ready = now.min(acting.ready);
                    commands.entity(entity).try_insert(acting);
                }
            }
            _ => {}
        }
    }
}
