//! What is different about a guard among mobs: against every player and
//! their companions, taking no notice of any other creature, nor any of it.

use shared::dark_gate::{GUARD_LEASH, ROUSED_LEASH};

use super::super::{Doing, Mob, cells_apart};
use crate::ServerWorld;
use shared::hall::GateAddress;

impl Mob {
    /// Whether it guards a dark gate, or did and is on its way into it.
    pub(crate) fn is_guard(&self) -> bool {
        self.guard.is_some()
    }

    /// Whether it is a guard walking into its gate, done with everyone.
    pub(in crate::entities) fn is_leaving(&self) -> bool {
        self.guard.as_ref().is_some_and(|guard| guard.leaving)
    }

    /// Nobody is near any more: a guard is back at its post by the time anyone
    /// comes again, and hunts nobody it met before. Any other mob is as it was.
    pub(in crate::entities) fn stand_down(&mut self) {
        let Some(guard) = &mut self.guard else {
            return;
        };
        guard.roused = false;
        let (post, watches) = (guard.post, guard.watches);
        self.put(post);
        self.heading = watches;
        self.doing = Doing::Idle;
        self.target = None;
        self.fight.pending = None;
        self.wariness = Default::default();
    }

    /// Whether going to `cell` would take a guard too far from its post.
    pub(in crate::entities) fn deserts(&self, cell: (i64, i64)) -> bool {
        self.guard.as_ref().is_some_and(|guard| {
            let leash = if guard.roused {
                ROUSED_LEASH
            } else {
                GUARD_LEASH
            };
            cells_apart(guard.post, cell) > leash
        })
    }
}

/// One of a gate's guards was harmed: all of them there are roused.
pub(in crate::entities) fn rouse(mobs: &mut [Mob]) {
    for guard in mobs.iter_mut().filter_map(|mob| mob.guard.as_mut()) {
        guard.roused = true;
    }
}

impl ServerWorld {
    /// `dead`, if it was guarding a gate, has fallen: it is a while before the
    /// gate sends another.
    pub(in crate::entities) fn guard_fell(&self, dead: &Mob) {
        let Some(guard) = dead.guard.as_ref().filter(|guard| !guard.leaving) else {
            return;
        };
        if let Some(gate) = GateAddress::for_world(self.seed, guard.entrance) {
            self.dark_gates.guard_fell(gate.seed(), guard.slot);
        }
    }
}
