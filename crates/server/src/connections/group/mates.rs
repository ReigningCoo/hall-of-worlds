//! Each client's group mates, noted on it every tick so code without the
//! `Groups` at hand (spells' Friend, The Way Inn's instances) can ask.

use shared::companion::GroupSlots;
use shared::id::Id;

use super::groups::Groups;
use crate::connections::Client;

/// Notes on every client the other members of its group (none outside one).
pub(super) fn note_mates(clients: &mut [Client], groups: &Groups) {
    for client in clients.iter_mut() {
        client.group.mates.clear();
        client.group.held_back = false;
        client.group.others = GroupSlots::default();
        client.group.counted = 0;
    }
    for group in groups.all.values() {
        for seat in &group.seats {
            let Some(j) = super::find(clients, seat.id) else {
                continue;
            };
            let others = group.seats.iter().map(|other| other.id);
            let mates = others.filter(|&other| other != seat.id).collect();
            clients[j].group.mates = mates;
            clients[j].group.counted = seat.hirelings;
            let slots = group.slots();
            clients[j].group.others = GroupSlots {
                players: slots.players.saturating_sub(1),
                hirelings: slots.hirelings.saturating_sub(seat.hirelings),
                ..slots
            };
            clients[j].group.held_back = group.seats.iter().any(|seat| !seat.won);
        }
    }
}

impl Client {
    /// Whether the character `id` is in this client's group.
    pub(crate) fn in_group_with(&self, id: Id) -> bool {
        self.group.mates.contains(&id)
    }

    /// Notes that this client has left its group, if anyone else was in it.
    pub(super) fn note_left(&mut self) {
        self.group.left = !self.group.mates.is_empty();
    }

    /// The other members of this client's group (none outside one).
    pub(crate) fn mates(&self) -> &[Id] {
        &self.group.mates
    }

    /// The places the rest of this client's group takes: its mates, their
    /// hirelings and its pending invites (none outside one).
    pub(crate) fn others_slots(&self) -> GroupSlots {
        self.group.others
    }

    /// Whether anyone in this client's group, logged out or not, hasn't
    /// finished the main story (never outside one).
    pub(crate) fn held_back(&self) -> bool {
        self.group.held_back
    }

    /// Notes `mates` as this client's group mates, for tests elsewhere.
    #[cfg(test)]
    pub(crate) fn set_mates_for_test(&mut self, mates: Vec<Id>) {
        self.group.others.players = mates.len() as u8;
        self.group.mates = mates;
    }

    /// Out of its group by its own doing, for tests elsewhere.
    #[cfg(test)]
    pub(crate) fn leave_group_for_test(&mut self) {
        self.note_left();
        self.group.mates.clear();
    }
}
