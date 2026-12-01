//! What The Way Inn's folk (`sites::inn::folk`) need of mobs: making one,
//! sending it somewhere, waking it, and taking it off its level. The inn
//! minds them itself; here they are only kept out of everything a mob would
//! otherwise do (`peaceful`): no fighting, hunting, guarding or listening.

use shared::id::Id;
use shared::mob::{Memory, Spawn};

use super::{Doing, Mob, Population, Someone, dressed};
use crate::ServerWorld;

/// One of the inn's folk as rolled (`spawn`), dressed in what it was rolled
/// with, about `role`.
pub(crate) fn inn_mob(world: &ServerWorld, spawn: &Spawn, role: crate::sites::inn::InnRole) -> Mob {
    let land = shared::mob::Habitat::typical(shared::climate::Biome::Grassland);
    let carrying = dressed(
        spawn.kind,
        &spawn.attributes,
        &spawn.gear,
        0,
        world.made_now(),
        &land,
    );
    Mob {
        memory: Memory::default(),
        inn: Some(role),
        ..Mob::new(crate::ids::new_id(), spawn, &carrying, 0)
    }
}

impl Mob {
    /// Whether it never fights and minds its own way: someone escorted, or
    /// one of the inn's folk.
    pub(crate) fn peaceful(&self) -> bool {
        self.escort.is_some() || self.inn.is_some()
    }

    /// Sends it walking to `cell` from `tick`, where it stops at rest (as
    /// going home: it remembers no other).
    pub(crate) fn walk_to(&mut self, cell: (i64, i64), tick: u64) {
        self.home = cell;
        self.doing = Doing::GoingHome { since: tick };
    }
}

impl Population {
    /// Lets one of its mobs act as soon as it can.
    pub(crate) fn wake(&mut self, id: Id, tick: u64) {
        if let Some(mob) = self.mobs.iter().find(|mob| mob.id == id) {
            self.due.insert((mob.energy.ready_at(tick, mob.speed), id));
        }
    }

    /// Puts a new mob on it, acting as soon as it can if it is doing
    /// anything.
    pub(crate) fn add_mob(&mut self, mob: Mob, tick: u64) {
        let id = mob.id;
        let doing = mob.doing != Doing::Idle;
        self.mobs.push(mob);
        if doing {
            self.wake(id, tick);
        }
    }

    /// Takes a mob off it: nothing is left of it there.
    pub(crate) fn take_mob(&mut self, id: Id) -> Option<Mob> {
        let index = self.mobs.iter().position(|mob| mob.id == id)?;
        self.due.retain(|&(_, due)| due != id);
        Some(self.mobs.remove(index))
    }

    /// Sets how a door on it hangs, as one of its mobs swung it: what
    /// `sites::mob_opened` keeps and tells (`None` off a site's level).
    pub(crate) fn swing_door(
        &mut self,
        place: (crate::storage::SiteId, u32),
        at: (i64, i64),
        swing: shared::door::Swing,
    ) -> Option<super::Opened> {
        let poi = self.doors.as_ref()?.poi;
        self.level.set_swing(at.0, at.1, swing);
        Some(super::Opened {
            place,
            poi,
            at,
            swing,
        })
    }
}

/// Lets the inn mind its folk, everyone playing as they stand now.
pub(super) fn mind_inn_folk(world: &mut ServerWorld, everyone: &[Someone], tick: u64) {
    if (world.populations.3).0.is_empty() {
        return;
    }
    let standing: Vec<crate::sites::inn::Standing> = (everyone.iter())
        .filter_map(|someone| Some((someone.level?, someone.position)))
        .collect();
    crate::sites::inn::run_folk(world, &standing, tick);
}
