//! What traps are doing, in memory only (traps plan PR 4): sequences' traps
//! still to go off, creatures held, and where each site's mobs last stood so
//! their moves into a trap's cell are seen. Never saved: a sequence or hold
//! is over by the time anyone comes back.

use std::collections::BTreeMap;

use shared::id::Id;
use shared::item::Quality;
use shared::ranged::Tangle;
use shared::trap::Device;

use super::TrapPlace;
use crate::storage::SiteId;

/// Who set a trap off, or is held by one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Victim {
    /// A player, by their entity id.
    Player(Id),
    /// A mob of the population on `place`.
    Mob { place: (SiteId, u32), id: Id },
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
    /// Where the trap is: one who leaves its cell is out of it.
    pub(crate) place: TrapPlace,
    pub(crate) cell: (i32, i32),
    pub(crate) trap: Id,
    pub(crate) device: Device,
    pub(crate) quality: Quality,
    pub(crate) tangle: Tangle,
    /// The action tick its second is up on.
    pub(crate) next: u64,
}

/// Every world's traps at work (`ServerWorld::traps`).
#[derive(Clone, Debug, Default)]
pub(crate) struct TrapsInPlay {
    pub(crate) due: Vec<Due>,
    pub(crate) holds: Vec<Hold>,
    /// Each site population's mobs' cells as last seen.
    pub(crate) mob_cells: BTreeMap<(SiteId, u32), BTreeMap<Id, (i64, i64)>>,
}
