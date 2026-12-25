//! Every group on the server, in memory only: its leader, members (kept while
//! logged out) and pending invites.

use bevy::prelude::*;
use shared::bonus::Effect;
use shared::companion::GroupSlots;
use shared::group::GroupId;
use shared::id::Id;
use shared::mob::EntityLook;
use std::collections::BTreeMap;
use std::time::Instant;

/// The groups, by id.
#[derive(Default)]
pub(crate) struct Groups {
    next: u64,
    pub(super) all: BTreeMap<GroupId, Group>,
    /// Ticks since members' looks were last checked (`keep.rs`).
    pub(super) since_looks: u32,
}

/// One group. Its leader is always one of its members.
pub(super) struct Group {
    pub(super) leader: Id,
    pub(super) seats: Vec<Seat>,
    pub(super) invites: Vec<Invite>,
    /// Members are to be told of it again (`tell.rs`).
    pub(super) changed: bool,
}

/// A member, as the others are told of them.
pub(super) struct Seat {
    pub(super) id: Id,
    pub(super) name: String,
    pub(super) look: EntityLook,
    pub(super) online: bool,
    /// Whether they have finished the main story, as last seen online.
    pub(super) won: bool,
    /// Their hirelings with them, as last counted online: each takes a place.
    pub(super) hirelings: u8,
    /// Their effects as the others were last told (`None`: not yet).
    pub(super) effects_told: Option<Vec<Effect>>,
    /// The others are to be told their Health and Mana (and they the
    /// others'), as they have just joined or come online.
    pub(super) fresh: bool,
}

/// An invite waiting for an answer.
pub(super) struct Invite {
    pub(super) id: Id,
    pub(super) name: String,
    pub(super) by: Id,
    pub(super) at: Instant,
}

impl Groups {
    /// The group this character is a member of.
    pub(super) fn of(&self, id: Id) -> Option<GroupId> {
        let member = |group: &Group| group.seats.iter().any(|seat| seat.id == id);
        self.all
            .iter()
            .find(|(_, group)| member(group))
            .map(|(&g, _)| g)
    }

    /// The group this character has an invite waiting from.
    pub(super) fn invited_to(&self, id: Id) -> Option<GroupId> {
        let invited = |group: &Group| group.invites.iter().any(|invite| invite.id == id);
        self.all
            .iter()
            .find(|(_, group)| invited(group))
            .map(|(&g, _)| g)
    }

    /// Every member of this character's group, if they are in one (group chat).
    pub(crate) fn members_of(&self, id: Id) -> Option<Vec<Id>> {
        let group = &self.all[&self.of(id)?];
        Some(group.seats.iter().map(|seat| seat.id).collect())
    }

    /// A new group of one, led by `seat`.
    pub(super) fn found(&mut self, seat: Seat) -> GroupId {
        self.next += 1;
        let id = GroupId(self.next);
        let group = Group {
            leader: seat.id,
            seats: vec![seat],
            invites: Vec::new(),
            changed: true,
        };
        self.all.insert(id, group);
        debug!("Group {} formed", id.0);
        id
    }

    /// How many groups there are (tests).
    #[cfg(test)]
    pub(crate) fn count(&self) -> usize {
        self.all.len()
    }
}

/// A number of places, far below what a `u8` holds.
fn count(places: usize) -> u8 {
    u8::try_from(places).unwrap_or(u8::MAX)
}

impl Group {
    /// The places taken, as the limit counts them: members, pending invites
    /// and every member's hirelings.
    pub(super) fn slots(&self) -> GroupSlots {
        let hirelings = self.seats.iter().map(|seat| seat.hirelings);
        GroupSlots {
            players: count(self.seats.len()),
            invites: count(self.invites.len()),
            hirelings: hirelings.fold(0, u8::saturating_add),
        }
    }

    pub(super) fn seat(&self, id: Id) -> Option<&Seat> {
        self.seats.iter().find(|seat| seat.id == id)
    }
}
