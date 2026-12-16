//! Each client's group mates, noted on it every tick so code without the
//! `Groups` at hand (spells' Friend, The Way Inn's instances) can ask.

use shared::id::Id;

use super::groups::Groups;
use crate::connections::Client;

/// Notes on every client the other members of its group (none outside one).
pub(super) fn note_mates(clients: &mut [Client], groups: &Groups) {
    for client in clients.iter_mut() {
        client.group.mates.clear();
    }
    for group in groups.all.values() {
        for seat in &group.seats {
            let Some(j) = super::find(clients, seat.id) else {
                continue;
            };
            let others = group.seats.iter().map(|other| other.id);
            let mates = others.filter(|&other| other != seat.id).collect();
            clients[j].group.mates = mates;
        }
    }
}

impl Client {
    /// Whether the character `id` is in this client's group.
    pub(crate) fn in_group_with(&self, id: Id) -> bool {
        self.group.mates.contains(&id)
    }

    /// The other members of this client's group (none outside one).
    pub(crate) fn mates(&self) -> &[Id] {
        &self.group.mates
    }

    /// Notes `mates` as this client's group mates, for tests elsewhere.
    #[cfg(test)]
    pub(crate) fn set_mates_for_test(&mut self, mates: Vec<Id>) {
        self.group.mates = mates;
    }
}
