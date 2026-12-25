//! What traps are doing, in memory only (traps plan PR 4): sequences' traps
//! still to go off, creatures held, and where each site's mobs last stood so
//! their moves into a trap's cell are seen; fire reaching cells and oil
//! burning (PR 8), the game hour snares last hunted in (PR 10). Never saved: a sequence, hold or fire is over by the time
//! anyone comes back.

use std::collections::BTreeMap;

use shared::id::Id;
use shared::item::Quality;
use shared::ranged::Tangle;
use shared::trap::{Device, SetTrap};

use super::{Showing, TrapPlace};
use crate::entities::MobPlaces;
use crate::storage::SiteId;

/// Who set a trap off, or is held by one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Victim {
    /// A player, by their entity id.
    Player(Id),
    /// A mob of the population on `place`.
    Mob { place: (SiteId, u32), id: Id },
    /// No one: fire set it off (a flaming trap, PR 8).
    Nobody,
}

/// A trap of a sequence to go off once the server's clock reaches `due_ms`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Due {
    pub(crate) place: TrapPlace,
    pub(crate) trap: Id,
    pub(crate) due_ms: u64,
    /// Who set the sequence off (an arrow trap's mark, PR 8).
    pub(crate) victim: Victim,
}

/// A creature held by a trap: struggling free (or climbing out) a second at
/// a time (`shared::trap::gets_free`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Hold {
    pub(crate) victim: Victim,
    /// Where the trap is, and the cell the creature was caught in (a net's
    /// reaches round its own; a mob's by its own population's level): one who
    /// leaves it is out of it.
    pub(crate) place: TrapPlace,
    pub(crate) cell: (i32, i32),
    pub(crate) trap: Id,
    pub(crate) device: Device,
    pub(crate) quality: Quality,
    pub(crate) tangle: Tangle,
    /// The action tick its second is up on.
    pub(crate) next: u64,
}

/// A trap gone off for one player alone, as their message is answered (their
/// step, a door opened, a part flipped): it has yet to reach the players
/// not among `met`, later in the same tick (`catches::catch_others`).
#[derive(Clone, Debug)]
pub(crate) struct Reaching {
    pub(crate) place: TrapPlace,
    /// As it was before going off.
    pub(crate) trap: SetTrap,
    pub(crate) victim: Victim,
    /// The players it has been tried on already.
    pub(crate) met: Vec<Id>,
}

/// Every world's traps at work (`ServerWorld::traps`).
#[derive(Clone, Debug, Default)]
pub(crate) struct TrapsInPlay {
    pub(crate) due: Vec<Due>,
    pub(crate) holds: Vec<Hold>,
    /// Traps gone off this tick with players still to reach.
    pub(crate) reaching: Vec<Reaching>,
    /// Bursts still to be seen (`burst.rs`).
    pub(crate) showing: Vec<Showing>,
    /// Each site population's mobs' cells as last seen.
    pub(crate) mob_cells: BTreeMap<(SiteId, u32), BTreeMap<Id, (i64, i64)>>,
    /// Fire to reach these cells (`fire.rs`).
    pub(crate) kindled: Vec<Kindled>,
    /// Oil and pitch burning (`fire.rs`).
    pub(crate) burning: Vec<Burning>,
    /// The game hour snares last hunted in (`hunt.rs`); none until the
    /// first tick.
    pub(crate) hunted_hour: Option<u64>,
}

impl TrapsInPlay {
    /// The wilderness's live areas have changed, and its mobs are where `mobs`
    /// says: those held stay held, and a sequence still finds who set it off.
    pub(crate) fn follow(&mut self, mobs: &MobPlaces) {
        let held = self.holds.iter_mut().map(|hold| &mut hold.victim);
        let due = self.due.iter_mut().map(|due| &mut due.victim);
        for victim in held.chain(due) {
            if let Victim::Mob { place, id } = victim
                && let Some(&now) = mobs.get(id)
            {
                *place = now;
            }
        }
    }
}

/// Fire reaching `cell` on `place` once the server's clock reaches `due_ms`:
/// a flaming trap there goes off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Kindled {
    pub(crate) place: TrapPlace,
    pub(crate) cell: (i32, i32),
    pub(crate) due_ms: u64,
}

/// A flaming trap's oil or pitch burning over `cells` on `place` until
/// `until_ms`, harming whoever is there each second (`next_ms`).
#[derive(Clone, Debug)]
pub(crate) struct Burning {
    pub(crate) place: TrapPlace,
    pub(crate) trap: SetTrap,
    pub(crate) cells: Vec<(i32, i32)>,
    pub(crate) until_ms: u64,
    pub(crate) next_ms: u64,
}

#[cfg(test)]
mod tests;
