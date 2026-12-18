//! A hireling sent to work for its owner (companions' home plan PR 11,
//! `crate::companions`' `work`): it walks to the cell beside what it works
//! at, turns to face it and stays there until the work is done or called
//! off, before following its owner again. The work itself is the
//! companions' side; here only where it goes and whether it is there.

use shared::dungeon::Level;
use shared::facing::Heading;
use shared::id::Id;
use shared::spot::Spot;

use super::super::{Doing, Mob};
use crate::ServerWorld;
use crate::storage::SiteId;

/// Where a hireling works: the cell it stands in and the cell it faces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct WorkSpot {
    pub(crate) stand: (i64, i64),
    pub(crate) faces: (i64, i64),
}

/// The free cell beside `at` nearest `from` to stand in to work at it: one
/// of its eight neighbours that can be walked on, with no furniture.
pub(crate) fn work_stand(level: &Level, at: (i64, i64), from: (i64, i64)) -> Option<WorkSpot> {
    let (x, y) = at;
    let around = (-1..=1).flat_map(|dx| (-1..=1).map(move |dy| (x + dx, y + dy)));
    around
        .filter(|&cell| cell != at)
        .filter(|&(cx, cy)| level.is_walkable(cx, cy) && level.furniture_at(cx, cy).is_none())
        .min_by_key(|&(cx, cy)| (cx - from.0).pow(2) + (cy - from.1).pow(2))
        .map(|stand| WorkSpot { stand, faces: at })
}

/// A companion sent to work (`Tie::work`): on its way while not there,
/// facing its work once there and at rest. `None` when it isn't working, to
/// follow as usual; else whether it needs a turn.
pub(super) fn go_to_work(mob: &mut Mob, tick: u64) -> Option<bool> {
    let work = mob.companion.as_ref()?.work?;
    let busy = !matches!(
        mob.doing,
        Doing::Idle | Doing::GoingHome { .. } | Doing::Settling { .. }
    ) && !mob.following_owner();
    if busy {
        return Some(false);
    }
    let was_idle = mob.doing == Doing::Idle;
    if mob.position != work.stand {
        if mob.home != work.stand || !matches!(mob.doing, Doing::GoingHome { .. }) {
            mob.walk_to(work.stand, tick);
            mob.target = None;
        }
        return Some(was_idle);
    }
    mob.home = work.stand;
    if was_idle {
        let faces = Spot::middle_of(work.faces);
        if let Some(heading) = Heading::towards(mob.spot, faces) {
            mob.heading = heading;
        }
    }
    Some(false)
}

impl ServerWorld {
    /// Sends companion `id` at `place` to work at `work`, or (`None`) back
    /// to following. Whether it is there.
    pub(crate) fn send_to_work(
        &mut self,
        place: (SiteId, u32),
        id: Id,
        work: Option<WorkSpot>,
    ) -> bool {
        let Some(mob) = self.companion_mob_mut(place, id) else {
            return false;
        };
        let Some(tie) = mob.companion.as_mut() else {
            return false;
        };
        if tie.work != work {
            tie.work = work;
            if work.is_none() && matches!(mob.doing, Doing::GoingHome { .. }) {
                mob.doing = Doing::Idle;
            }
        }
        true
    }

    /// Where companion `id` at `place` stands and faces, and whether it is
    /// at its work spot, at rest.
    pub(crate) fn at_work(&self, place: (SiteId, u32), id: Id) -> Option<(Spot, Heading, bool)> {
        let population = self.populations.0.get(&place)?;
        let mob = population.mobs.iter().find(|mob| mob.id == id)?;
        let tie = mob.companion.as_ref()?;
        let there = tie
            .work
            .is_none_or(|work| mob.position == work.stand && matches!(mob.doing, Doing::Idle));
        Some((mob.spot, mob.heading, there))
    }
}
