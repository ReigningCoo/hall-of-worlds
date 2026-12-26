//! The places hirelings take in a group, kept right between one tick's groups
//! and the next: a member gaining one takes a place its mates can't fill in
//! the same tick, and one letting theirs go frees it at once.

use super::Groups;
use crate::connections::Client;

/// Client `i` may have gained or lost hirelings: its group mates among
/// `clients` count them as they are now.
pub(crate) fn recount(clients: &mut [Client], i: usize) {
    let client = &mut clients[i];
    if !super::playing(client) || client.group.mates.is_empty() {
        return;
    }
    let now = crate::companions::hirelings_with(client);
    let before = std::mem::replace(&mut client.group.counted, now);
    if now == before {
        return;
    }
    let me = client.entity_id();
    for mate in clients.iter_mut().filter(|one| one.in_group_with(me)) {
        let hirelings = &mut mate.group.others.hirelings;
        *hirelings = hirelings.saturating_add(now).saturating_sub(before);
    }
}

/// Every client's group counted afresh, wherever its members are.
pub(crate) fn recount_all(clients: &mut [Client], groups: &mut Groups) {
    super::keep::count_hirelings(clients, groups);
    super::mates::note_mates(clients, groups);
}
