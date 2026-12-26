//! Groups (`shared::group`): asks queued on each `Client` as they arrive,
//! then done once every client's messages this tick have been read, when
//! everyone can be reached (`ask.rs`, finding an invitee by name as chat's
//! tells do); every group kept honest each tick (`keep.rs`: members logging in
//! and out, the leader handed on, invites lapsing, the group ending); members
//! told of each other (`tell.rs`) and each other's Health, Mana and effects
//! (`share.rs`) and where they are on the same map (`whereabouts.rs`); each
//! client's group mates noted on it (`mates.rs`) for spells' Friend and The
//! Way Inn; the places hirelings take kept right within a tick
//! (`places.rs`); traps and secret doors a member learns, learnt by the
//! others (`found.rs`). Groups live in memory only (`Groups`), never saved.

mod ask;
mod found;
mod groups;
mod keep;
mod mates;
mod places;
mod share;
mod tell;
mod whereabouts;

use shared::group::GroupAsk;

pub(crate) use found::{Found, share_found};
pub(crate) use groups::Groups;
pub(crate) use places::{recount, recount_all};

/// The most asks a client may have waiting in a tick; more are dropped.
const MOST_ASKED: usize = 16;

/// A client's part in groups this tick: what it asked, whether its Health
/// and Mana were sent to it (`Client::send_vitals`), so its group is told
/// too, and who its group mates are.
#[derive(Default)]
pub(crate) struct GroupState {
    asked: Vec<GroupAsk>,
    vitals_sent: bool,
    /// The other members of its group, online or not (`mates.rs`).
    mates: Vec<shared::id::Id>,
    /// They have just left it, or been removed (`take_left`).
    left: bool,
    /// The places they, their hirelings and pending invites take
    /// (`mates.rs`).
    others: shared::companion::GroupSlots,
    /// Its own hirelings, as its mates' `others` count them (`places.rs`).
    counted: u8,
    /// One of them hasn't won (`mates.rs`): gates are dark for all of them.
    held_back: bool,
    /// Where each mate was last told to be (`whereabouts.rs`).
    told_where: whereabouts::Told,
    /// What it learnt this tick, for its mates (`found.rs`).
    found: Vec<Found>,
}

impl super::Client {
    /// Queues a group ask for once every message is read. Always `true`.
    pub(super) fn ask_group(&mut self, ask: GroupAsk) -> bool {
        if self.group.asked.len() < MOST_ASKED {
            self.group.asked.push(ask);
        }
        true
    }

    /// Whether it has left a group, or been removed from one, since last
    /// asked.
    pub(crate) fn take_left_group(&mut self) -> bool {
        std::mem::take(&mut self.group.left)
    }

    /// Its Health and Mana were sent to it: its group is told too.
    pub(super) fn vitals_changed(&mut self) {
        self.group.vitals_sent = true;
    }
}

/// Does what each client asked of groups, then keeps every group honest and
/// tells members of each other's changes.
pub(super) fn do_groups(clients: &mut [super::Client], groups: &mut Groups, tick: u64, size: u8) {
    run(clients, groups, tick, size, std::time::Instant::now());
}

/// `do_groups` at `now` (tests choose it).
fn run(
    clients: &mut [super::Client],
    groups: &mut Groups,
    tick: u64,
    size: u8,
    now: std::time::Instant,
) {
    keep::count_hirelings(clients, groups);
    for i in 0..clients.len() {
        for ask in std::mem::take(&mut clients[i].group.asked) {
            if !playing(&clients[i]) {
                break;
            }
            ask::answer(clients, groups, i, ask, size, now);
        }
    }
    keep::keep_groups(clients, groups, size, now);
    share::share(clients, groups, tick);
    mates::note_mates(clients, groups);
    whereabouts::tell_whereabouts(clients, groups, tick);
    whereabouts::forget_outside(clients, groups);
}

/// Whether a client is playing and staying.
pub(crate) fn playing(client: &super::Client) -> bool {
    !client.is_gone() && client.phase == super::Phase::Playing
}

/// The client playing the character of this id.
fn find(clients: &[super::Client], id: shared::id::Id) -> Option<usize> {
    clients
        .iter()
        .position(|c| playing(c) && c.entity_id() == id)
}

#[cfg(test)]
mod tests;
