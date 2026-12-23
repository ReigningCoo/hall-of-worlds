//! When the player's side last fought: the last attack by or on the player,
//! their target, their companions or their group and its companions
//! (`common::Attacked` is only the player's own, for music and targets).
//! Health bars near a fight go by it.

use std::collections::HashMap;

use bevy::prelude::*;
use shared::ability::Ability;
use shared::combat::HarmKind;
use shared::id::Id;
use shared::protocol::{Landed, ServerMessage};
use shared::sheet::Feeling;

use crate::common::{Other, OwnGroup, Target};
use crate::connection::FromServer;

/// When the last such attack was, in the app's seconds.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct LastFight(pub Option<f64>);

pub(super) fn note_fights(
    mut from_server: MessageReader<FromServer>,
    time: Res<Time>,
    (group, target): (Res<OwnGroup>, Res<Target>),
    others: Query<&Other>,
    mut last: ResMut<LastFight>,
) {
    if from_server.is_empty() {
        return;
    }
    let feelings: HashMap<Id, Feeling> = (others.iter())
        .map(|other| (other.id, other.feeling))
        .collect();
    let involved = |id: Id| target.0 == Some(id) || group.is_ours(id);
    let enemy = |id: Id| feelings.get(&id) == Some(&Feeling::Unfriendly);
    let attacked = (from_server.read())
        .filter(|FromServer(message)| is_attack(message, &involved, &enemy))
        .count();
    if attacked > 0 {
        last.0 = Some(time.elapsed_secs_f64());
    }
}

/// Whether a message tells of an attack by or on the player or someone
/// `involved`. A spell is one only if an `enemy` casts it or is its target:
/// friends heal each other.
fn is_attack(
    message: &ServerMessage,
    involved: &dyn Fn(Id) -> bool,
    enemy: &dyn Fn(Id) -> bool,
) -> bool {
    // `None` is the player.
    let ours = |who: &Option<Id>| who.is_none_or(involved);
    let against = |who: &Option<Id>| who.is_some_and(enemy);
    match message {
        ServerMessage::AbilityStarted {
            who,
            ability,
            target,
            ..
        } => {
            let blow = matches!(
                ability,
                Ability::Attack | Ability::RangedAttack | Ability::Kick | Ability::Bash
            );
            // At themselves: a kick at a door, a spell on oneself.
            who != target
                && (ours(who) || ours(target))
                && (blow || (*ability == Ability::Magic && (against(who) || against(target))))
        }
        ServerMessage::AbilityLanded {
            who,
            target,
            landed: Landed::Hit { kind, .. },
        } => match kind {
            HarmKind::Blow => who != target,
            HarmKind::Magic => against(who) || against(target),
            HarmKind::Poison | HarmKind::Bleed => false,
        },
        ServerMessage::AbilityLanded {
            landed: Landed::Blocked,
            ..
        } => true,
        ServerMessage::Harmed { id, kind, .. } => {
            matches!(kind, HarmKind::Blow | HarmKind::Magic) && involved(*id)
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests;
