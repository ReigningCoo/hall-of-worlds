//! The mobs a trap can reach: those on its place's own level, and those of
//! the wilderness's live areas the place is set into, by the trap's cells.

use super::TrapPlace;
use crate::ServerWorld;
use crate::entities::trapped::{TrapMob, mobs_for_traps};
use crate::storage::SiteId;

/// A mob on a trap's place.
pub(super) struct MobOn {
    pub(super) mob: TrapMob,
    /// The population it is in.
    pub(super) population: (SiteId, u32),
    /// The level what it has falls on: 0 in the wilderness, where a
    /// population's number is its area's.
    pub(super) index: u32,
    /// Its cell on the trap's place.
    pub(super) at: (i32, i32),
}

impl MobOn {
    /// The cell of its own population's level that is `cell` of the place.
    pub(super) fn here(&self, cell: (i32, i32)) -> (i64, i64) {
        let (x, y) = self.mob.cell;
        let (dx, dy) = (cell.0 - self.at.0, cell.1 - self.at.1);
        (x + i64::from(dx), y + i64::from(dy))
    }
}

/// Every mob standing on `place`.
pub(super) fn mobs_on(world: &ServerWorld, place: TrapPlace) -> Vec<MobOn> {
    let mut found = Vec::new();
    for population in world.populations_on(place.site, place.index) {
        let index = match population.0 {
            SiteId::Wilderness => 0,
            _ => population.1,
        };
        for mob in mobs_for_traps(world, population) {
            let (site, level, (x, y)) = world.kept_at(population, mob.cell);
            if (site, level) != (place.site, place.index) {
                continue;
            }
            let (Ok(x), Ok(y)) = (i32::try_from(x), i32::try_from(y)) else {
                continue;
            };
            found.push(MobOn {
                mob,
                population,
                index,
                at: (x, y),
            });
        }
    }
    found
}
