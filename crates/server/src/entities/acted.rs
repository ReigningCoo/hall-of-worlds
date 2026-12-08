//! Abilities begun or called off this tick, told to everyone who sees whoever
//! began them (animation plan PR 3, owner 2026-12-07: others are seen acting).
//! The one acting, and a player it is aimed at, are told already by their own
//! `AbilityStarted`; everyone else in sight hears it here, `who` naming the
//! creature and `target` `None` only when it is aimed at them.

use shared::ability::Ability;
use shared::id::Id;
use shared::protocol::{Busy, CastNews, Landed, ServerMessage};

use super::fight::MobBlow;
use crate::connections::Client;

/// One ability begun, or called off, by a player or a mob (`ServerWorld::acted`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Acted {
    /// Who began it.
    pub who: Id,
    pub ability: Ability,
    /// Who it is aimed at: `None` at themselves.
    pub target: Option<Id>,
    pub lands_in: u32,
    pub ready_in: u32,
    /// Called off before it landed.
    pub cancelled: bool,
    /// A player told already (a mob's target, by `take_mob_blows`).
    pub told: Option<Id>,
}

impl Acted {
    /// A mob's blow or shot begun (`MobBlow::Started`).
    pub(crate) fn of_mob(blow: &MobBlow) -> Option<Self> {
        let MobBlow::Started {
            mob,
            target,
            ability,
            lands_in,
            ready_in,
        } = *blow
        else {
            return None;
        };
        Some(Self {
            who: mob,
            ability,
            target: Some(target),
            lands_in,
            ready_in,
            cancelled: false,
            told: Some(target),
        })
    }

    /// A player's own `AbilityStarted` (`who: None`), as others are told it.
    pub(crate) fn of_player(who: Id, message: &ServerMessage) -> Option<Self> {
        let ServerMessage::AbilityStarted {
            who: None,
            ability,
            target,
            lands_in,
            ready_in,
        } = *message
        else {
            return None;
        };
        Some(Self {
            who,
            ability,
            target,
            lands_in,
            ready_in,
            cancelled: false,
            told: None,
        })
    }

    /// What `me`, who sees `who` but isn't it, is told.
    pub(crate) fn told_to(&self, me: Id) -> ServerMessage {
        // Aimed at themselves: at `who` for everyone else.
        let at = self.target.unwrap_or(self.who);
        let target = (at != me).then_some(at);
        if self.cancelled {
            return ServerMessage::AbilityLanded {
                who: Some(self.who),
                target,
                landed: Landed::Cancelled,
            };
        }
        ServerMessage::AbilityStarted {
            who: Some(self.who),
            ability: self.ability,
            target,
            lands_in: self.lands_in,
            ready_in: self.ready_in,
        }
    }
}

/// Tells a client of every ability begun by someone it sees, unless it began it
/// or was told already.
pub(super) fn tell_acted(client: &mut Client, acted: &[Acted]) {
    let me = client.entity_id();
    for one in acted {
        let told = one.who == me || one.told == Some(me);
        if told || !client.seen_entities.contains_key(&one.who) {
            continue;
        }
        client.link.send(&one.told_to(me));
    }
}

/// Tells a client of every cast's gestures by someone else it sees.
pub(super) fn tell_casts(client: &mut Client, news: &[(Id, CastNews)]) {
    let me = client.entity_id();
    for (who, news) in news {
        if *who != me && client.seen_entities.contains_key(who) {
            client
                .link
                .send(&ServerMessage::Cast(Some(*who), news.clone()));
        }
    }
}

/// Tells a client what everyone else it sees is busy at.
pub(super) fn tell_busy(client: &mut Client, busy: &[(Id, Busy, u32)]) {
    let me = client.entity_id();
    for &(who, busy, ticks) in busy {
        if who != me && client.seen_entities.contains_key(&who) {
            client
                .link
                .send(&ServerMessage::Busy(Some(who), busy, ticks));
        }
    }
}

#[cfg(test)]
mod tests;
