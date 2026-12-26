//! Flyers' heights (Bestiary plan PR 17, `shared::flight`): each flying mob,
//! every tick, goes high while it travels, low while it has someone in its
//! sights, and lands to rest once still a while where a walker could stand.
//! Players see the change (`EntityLook::flight`, `ServerMessage::Flight`);
//! blows reach it only while low or landed (`combat::Body::flying`).

use shared::flight::{Aloft, Flight, flies, walks_too};
use shared::movement::mob_can_stand;
use shared::spot::Spot;

mod roost;
pub(super) use roost::roost_all;

use super::Mob;
use crate::ServerWorld;

/// A flyer's height and how long it has been still. Not saved: a flyer
/// loaded again starts landed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Wings {
    pub(crate) now: Flight,
    /// Where it was last tick.
    last: Spot,
    /// The tick it last moved.
    still_since: u64,
    /// The tick it last took off or landed.
    changed: u64,
    /// Roosting (`roost.rs`): it lands as soon as it is still.
    roosting: bool,
}

impl Wings {
    /// Where it was is `cells` further along: counted on another copy of the
    /// planet (`wild::turned`).
    pub(super) fn shift(&mut self, cells: i64) {
        self.last = self.last.offset(cells * shared::spot::CELL_SPAN, 0);
    }

    /// A new mob's wings, if it flies: a flying kind not kept in a pen (a
    /// dovecote's pigeons stay in, walking). Landed to begin with.
    pub(super) fn of(kind: shared::creature::CreatureKind, penned: bool, at: Spot) -> Option<Self> {
        (flies(kind) && !penned).then_some(Self {
            now: Flight::Landed,
            last: at,
            still_since: 0,
            changed: 0,
            roosting: false,
        })
    }
}

impl Mob {
    /// How high it flies, if it does.
    pub(crate) fn flight(&self) -> Option<Flight> {
        self.wings.map(|wings| wings.now)
    }

    #[cfg(test)]
    pub(super) fn fly_for_test(&mut self, now: Flight) {
        if let Some(wings) = &mut self.wings {
            wings.now = now;
        }
    }
}

/// Every flyer's height this tick.
pub(super) fn fly_all(world: &mut ServerWorld, tick: u64) {
    for population in world.populations.0.values_mut() {
        let level = &population.level;
        for mob in &mut population.mobs {
            // Breathing, it keeps to the height it drew breath at.
            if mob.breathing().is_some() {
                continue;
            }
            let walks = walks_too(mob.kind);
            let (spot, position, fighting) = (mob.spot, mob.position, mob.target.is_some());
            let Some(wings) = mob.wings.as_mut() else {
                continue;
            };
            let moved = spot != wings.last;
            if moved {
                (wings.last, wings.still_since) = (spot, tick);
            }
            let now = Aloft {
                moved,
                fighting,
                still_for: match wings.roosting {
                    true => u64::MAX,
                    false => tick.saturating_sub(wings.still_since),
                },
                since: tick.saturating_sub(wings.changed),
                can_land: mob_can_stand(level, position.0, position.1),
            };
            let next = match walks {
                true => wings.now.next_walking(now),
                false => wings.now.next(now),
            };
            if (next == Flight::Landed) != (wings.now == Flight::Landed) {
                wings.changed = tick;
            }
            wings.now = next;
        }
    }
}

#[cfg(test)]
mod tests;
