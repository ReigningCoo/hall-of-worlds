//! What the server tells of the player's group into `common::OwnGroup`: its
//! members and invites, members' Health and Mana (`Vitals` with a `who`),
//! effects and places on the map, an invite for the player (the requester)
//! and its going, the group ending, the companions shown down the left.
//! Forgotten on logging out, playing another character, or the first welcome
//! after losing the connection (the server tells it again, if it hasn't
//! ended).

use bevy::prelude::*;
use shared::companion::CompanionNews;
use shared::group::GroupNews;
use shared::protocol::ServerMessage;

use super::state::{Asked, MayHaveEnded};
use crate::common::{GameView, OwnGroup, Session, ToldVitals};
use crate::connection::{ConnectionGone, FromServer};

/// Puts one piece of news into the group and the invite waiting.
pub(super) fn apply(group: &mut OwnGroup, asked: &mut Asked, news: &GroupNews) {
    match news {
        GroupNews::Members {
            leader,
            members,
            invited,
            size,
        } => {
            group.leader = Some(*leader);
            group.members = members.clone();
            group.invited = invited.clone();
            group.size = *size;
            let ids: Vec<_> = members.iter().map(|member| member.id).collect();
            let companions: Vec<_> = group.companions.iter().map(|c| c.look.id).collect();
            (group.vitals).retain(|id, _| ids.contains(id) || companions.contains(id));
            group.effects.retain(|id, _| ids.contains(id));
            group.places.retain(|id, _| ids.contains(id));
        }
        GroupNews::Invited { by, name } => asked.0 = Some((*by, name.clone())),
        GroupNews::Uninvited { by } => {
            if asked.0.as_ref().is_some_and(|(asker, _)| asker == by) {
                asked.0 = None;
            }
        }
        GroupNews::Effects { who, effects } => {
            group.effects.insert(*who, effects.clone());
        }
        GroupNews::Where {
            who,
            spot: Some(spot),
        } => {
            group.places.insert(*who, *spot);
        }
        GroupNews::Where { who, spot: None } => {
            group.places.remove(who);
        }
        GroupNews::Ended => group.end(),
        // Said in chat (`chat`).
        GroupNews::Refused(_) => {}
    }
}

pub(super) fn read_server(
    mut from_server: MessageReader<FromServer>,
    time: Res<Time>,
    mut group: ResMut<OwnGroup>,
    mut asked: ResMut<Asked>,
    mut may_have_ended: ResMut<MayHaveEnded>,
) {
    for FromServer(message) in from_server.read() {
        match message {
            ServerMessage::Welcome { character, .. } => {
                let me = character.map(|character| character.0);
                if std::mem::take(&mut may_have_ended.0) || group.me != me {
                    *group = OwnGroup { me, ..default() };
                    asked.0 = None;
                }
            }
            ServerMessage::Group(news) => apply(&mut group, &mut asked, news),
            ServerMessage::Companion(CompanionNews::Shown(shown)) => {
                group.companions = shown.clone();
            }
            ServerMessage::Vitals {
                who: Some(who),
                health,
                mana,
            } => {
                let told = ToldVitals {
                    health: *health,
                    mana: *mana,
                    at: time.elapsed_secs_f64(),
                };
                group.vitals.insert(*who, told);
            }
            _ => {}
        }
    }
}

/// The connection has gone: an invite can't be answered any more, and the
/// group, still shown, is told again after the next welcome if it is there.
pub(super) fn doubt_when_gone(
    _: On<ConnectionGone>,
    mut asked: ResMut<Asked>,
    mut may_have_ended: ResMut<MayHaveEnded>,
) {
    asked.0 = None;
    may_have_ended.0 = true;
}

/// Forgets the group on logging out.
pub(super) fn forget_when_gone(
    session: Res<Session>,
    view: Res<State<GameView>>,
    mut group: ResMut<OwnGroup>,
    mut asked: ResMut<Asked>,
) {
    let gone = !session.is_playing() || *view.get() == GameView::Connecting;
    if gone && (group.in_group() || asked.0.is_some() || !group.companions.is_empty()) {
        group.end();
        // Told again on logging in, with the group.
        group.companions.clear();
        group.vitals.clear();
        asked.0 = None;
    }
}
