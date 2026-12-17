//! Knocked out, not killed (owner, 2026-12-16): a companion at 0 Health lies
//! where it falls, left alone by everyone (`foes::in_mob_fights`), until its
//! Health is back to `GET_UP_PER_MILLE`, refilling as anyone's does out of a
//! fight or healed by a spell. Getting up while a fight is still on, it is
//! shaken: fear from being hurt counts double until it calms
//! (`follow.rs`), unless it knows no fear.

use shared::id::Id;

use super::super::think::Wake;
use super::super::{Doing, Mob};
use crate::ServerWorld;
use crate::combat::health_left;

/// How much of its Health a knocked-out companion has back when it gets up,
/// per mille (owner's first guess: 25%).
pub(super) const GET_UP_PER_MILLE: u16 = 250;

impl Mob {
    /// A companion's Health has run out: it lies where it is, doing
    /// nothing, and nobody has it in their sights any more.
    pub(in crate::entities) fn knock_out(&mut self) {
        let Some(tie) = self.companion.as_mut() else {
            return;
        };
        tie.out = true;
        tie.shaken = None;
        self.doing = Doing::Idle;
        self.target = None;
        self.fight.pending = None;
        self.foes = Default::default();
    }

    /// Takes all its Health and knocks it out (developer tools, or made
    /// again from a save that had it knocked out).
    pub(crate) fn lay_out(&mut self, tick: u64) {
        let (most, left) = (self.limits(), self.health(tick));
        self.vitals.hurt(left, most, tick, 0);
        self.knock_out();
    }

    /// Whether, knocked out, it has enough Health back to get up.
    fn ready_to_get_up(&self, tick: u64) -> bool {
        self.knocked_out() && health_left(&self.vitals, self.limits(), tick) >= GET_UP_PER_MILLE
    }

    /// Doubles the hurt that makes it afraid while it is shaken (`Tie::shaken`),
    /// unless its script knows no fear (Berserker, PR 12).
    pub(in crate::entities) fn shaken_hurt(&self, hurt: i32) -> i32 {
        let fearless = self.script_def().is_some_and(|def| def.fearless);
        match !fearless
            && self
                .companion
                .as_ref()
                .is_some_and(|tie| tie.shaken.is_some())
        {
            true => (hurt * 2).min(100),
            false => hurt,
        }
    }
}

impl ServerWorld {
    /// Knocked-out companions with enough Health back get up, shaken until
    /// they have seen no enemy for a while (each wakes to think again).
    /// Those that got up.
    pub(crate) fn get_companions_up(&mut self, tick: u64) -> Vec<Id> {
        let mut up = Vec::new();
        for population in self.populations.0.values_mut() {
            for mob in population
                .mobs
                .iter_mut()
                .filter(|mob| mob.ready_to_get_up(tick))
            {
                if let Some(tie) = mob.companion.as_mut() {
                    tie.out = false;
                    tie.shaken = (!tie.fearless).then_some(tick);
                }
                mob.wake(Wake::Alarm);
                population.due.insert((mob.next_due(tick), mob.id));
                up.push(mob.id);
            }
        }
        up
    }

    /// Knocks out the companion `id`, wherever it is (developer tools).
    pub(crate) fn knock_out_companion(&mut self, id: Id, tick: u64) -> bool {
        let mobs = self.populations.0.values_mut().flat_map(|p| &mut p.mobs);
        let Some(mob) = mobs
            .into_iter()
            .find(|mob| mob.id == id && mob.companion.is_some())
        else {
            return false;
        };
        mob.lay_out(tick);
        true
    }
}
