//! Knowledge shared in a group (traps plan PR 5): traps and secret doors any
//! member finds, and traps any member sets, are learnt by the others online
//! on the same world. What each client learnt is queued on it as it learns
//! (`Client::found`), then handed on once a tick (`share_found`). Members
//! offline then miss it, as groups are kept in memory only.

use shared::door::Swing;
use shared::id::Id;

use crate::connections::Client;
use crate::sites::traps::TrapPlace;
use crate::storage::{RememberedTrap, SiteId};

/// Something a member has just learnt, for their mates.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Found {
    /// A trap, found or identified.
    Trap {
        place: TrapPlace,
        id: Id,
        known: RememberedTrap,
    },
    /// A secret door: each site level and cell it is kept at, and its swing.
    Door {
        places: Vec<(SiteId, u32, (i64, i64))>,
        swing: Swing,
    },
}

/// The most a client may have queued in a tick; more are dropped.
const MOST_FOUND: usize = 64;

impl Client {
    /// Queues something learnt for its group mates.
    pub(crate) fn found(&mut self, found: Found) {
        if self.group.found.len() < MOST_FOUND {
            self.group.found.push(found);
        }
    }
}

/// Every tick: each client's mates in `clients` (one world's) learn what it
/// found; the queues are emptied either way.
pub(crate) fn share_found(clients: &mut [Client]) {
    let mut learnt: Vec<(Id, Found)> = Vec::new();
    for client in clients.iter_mut() {
        let who = client.entity_id();
        learnt.extend(
            std::mem::take(&mut client.group.found)
                .into_iter()
                .map(|f| (who, f)),
        );
    }
    for (who, found) in learnt {
        for mate in clients.iter_mut().filter(|c| c.in_group_with(who)) {
            match &found {
                Found::Trap { place, id, known } => _ = mate.remember_trap(*place, *id, *known),
                Found::Door { places, swing } => {
                    crate::sites::learn_mates_door(mate, places, *swing);
                }
            }
        }
    }
}
