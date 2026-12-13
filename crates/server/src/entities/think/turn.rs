//! `Before`: a mob as it was before its turn, to wake it for what the turn
//! changed and to name what it did.

use std::mem::{Discriminant, discriminant};

use super::super::{Doing, Mob};
use super::{Intention, Wake};

/// What a mob was doing and whether it could shoot, as its turn began.
pub(in crate::entities) struct Before {
    doing: Discriminant<Doing>,
    could_shoot: bool,
}

impl Before {
    /// `mob` as its turn begins, forgetting what it did last turn.
    pub(in crate::entities) fn of(mob: &mut Mob) -> Self {
        mob.think.acted = None;
        Self {
            doing: discriminant(&mob.doing),
            could_shoot: mob.can_shoot(),
        }
    }

    /// Its turn is over: what it was doing done or changed wakes it, and so
    /// does no longer being able to shoot; what it did, if its turn named
    /// nothing, is what it is doing.
    pub(in crate::entities) fn after(self, mob: &mut Mob) {
        if discriminant(&mob.doing) != self.doing {
            mob.think.wake(Wake::Done);
        }
        if self.could_shoot && !mob.can_shoot() {
            mob.think.wake(Wake::AmmoOut);
        }
        if mob.think.acted.is_none() {
            mob.think.acted = Intention::of_doing(&mob.doing);
        }
    }
}

impl Mob {
    /// Whether it can shoot now (`archer`).
    fn can_shoot(&self) -> bool {
        self.archery.as_ref().is_some_and(|archery| archery.ready())
    }

    /// It does `intention` in this turn (named for Inspect, and for the brains).
    pub(in crate::entities) fn acts(&mut self, intention: Intention) {
        self.think.acted = Some(intention);
    }
}
