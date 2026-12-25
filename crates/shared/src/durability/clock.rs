//! Decay's clock (durability plan PR 2): as yeast's, casks' and resting
//! food's, playtime while carried and real time on the ground, each second
//! counted at the pace its warmth gives (`food::warmth_percent`) for what
//! rots. The server lets carried time pass as it counts playtime, stamps
//! what is put down, and settles what lies in a player's reach.

use serde::{Deserialize, Serialize};

use super::pouch::kept_times;
use super::preserve::lifetime;
use super::rot_off::{Rotted, rot};
use crate::food::{CARRIED_CELSIUS, warmth_percent};
use crate::item::{Inventory, Item};

const HOUR: u64 = 3600;

/// An item's decay clock, beside its `Condition`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Decay {
    /// Decay towards its next hundredth of a percent: seconds × pace (in
    /// percent) × `FULL`, a hundredth gone each lifetime × 100 of them.
    pub part: u64,
    /// When it was put on the ground (seconds since 1970), while it lies
    /// there.
    pub lying_since: Option<u64>,
    /// Salted (`salt.rs`): meat keeps far longer, a hide stops rotting.
    pub salted: bool,
}

/// What passing time did to things that decay: whether their player needs
/// telling, and what rotted off a stack to be put somewhere (`rot_off.rs`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Decayed {
    /// Something spoiled into its spoiled form.
    pub spoiled: bool,
    /// Something's time left passed a whole hour, which its popup shows.
    pub hour_passed: bool,
    /// Rotten ones taken off stacks, spoiled, not yet put anywhere: by
    /// whoever keeps the stack, into the same grid or pile.
    pub rotted: Vec<Rotted>,
}

impl Decayed {
    /// Whether anything changed that its player sees.
    pub fn seen(&self) -> bool {
        self.spoiled || self.hour_passed
    }

    fn and(mut self, other: Self) -> Self {
        self.spoiled |= other.spoiled;
        self.hour_passed |= other.hour_passed;
        self.rotted.extend(other.rotted);
        self
    }

    /// What rotted off, as items.
    pub fn rotted_items(self) -> impl Iterator<Item = crate::item::Item> {
        self.rotted.into_iter().map(|one| one.item)
    }
}

/// Lets `secs` pass for one item (not what is on or in it) at `celsius`,
/// lasting `times` as long for where it lies (`kept_times`).
fn pass(item: &mut Item, secs: u64, celsius: i32, times: u64) -> Decayed {
    let Some(life) = lifetime(item) else {
        return Decayed::default();
    };
    let pace = match life.warmth {
        true => u64::from(warmth_percent(celsius)),
        false => 100,
    };
    let full = u64::from(super::FULL);
    let per = life.seconds.max(1) * 100;
    let left_hours = |now: u16| u64::from(now) * life.seconds * times / full / HOUR;
    let before = left_hours(item.condition.now);
    item.decay.part = (item.decay.part).saturating_add(secs.saturating_mul(pace * full) / times);
    let gone = (item.decay.part / per).min(full) as u16;
    item.decay.part %= per;
    let condition = &mut item.condition;
    condition.now = condition.now.saturating_sub(gone);
    condition.ceiling = condition.ceiling.saturating_sub(gone);
    Decayed {
        hour_passed: left_hours(item.condition.now) != before,
        ..Decayed::default()
    }
}

impl Item {
    /// Every stack in it: itself with those on it, then those inside, each
    /// let `secs` pass (or, lying, the time until `now`) by `passed`; a
    /// counted stack reaching 0% spoils whole, a rotten one in a stack of
    /// separate items comes off (`rot_off.rs`). It lasts `times` as long for
    /// what it lies in, and what is inside for lying in it.
    fn each_decay(
        &mut self,
        passed: &mut impl FnMut(&mut Item) -> Option<u64>,
        celsius: i32,
        times: u64,
    ) -> Decayed {
        let mut decayed = Decayed::default();
        if let Some(secs) = passed(self) {
            decayed = pass(self, secs, celsius, times);
        }
        for member in &mut self.above {
            if let Some(secs) = passed(member) {
                decayed = decayed.and(pass(member, secs, celsius, times));
            }
        }
        let (spoiled, off) = rot(self);
        decayed.spoiled |= spoiled;
        decayed
            .rotted
            .extend(off.map(|item| Rotted { inside: None, item }));
        let mut contents = std::mem::take(&mut self.contents);
        for placed in &mut contents {
            let times = kept_times(self, &placed.item);
            let mut inner = placed.item.each_decay(passed, celsius, times);
            for one in inner.rotted.iter_mut().filter(|one| one.inside.is_none()) {
                one.inside = Some(self.id);
            }
            decayed = decayed.and(inner);
        }
        self.contents = contents;
        decayed
    }

    /// Carried, it decays `secs` of playtime at `celsius`; just picked up
    /// from the ground, the real time it lay there, until `now`, instead.
    pub fn decay(&mut self, secs: u32, now: u64, celsius: i32) -> Decayed {
        let mut passed = |item: &mut Item| {
            Some(match item.decay.lying_since.take() {
                Some(since) => now.saturating_sub(since),
                None => u64::from(secs),
            })
        };
        self.each_decay(&mut passed, celsius, 1)
    }

    /// Put on the ground at `now`: its clock runs in real time.
    pub fn lay_decay_down(&mut self, now: u64) {
        let mut stamp = |item: &mut Item| {
            if super::decay_rule(item).is_some() {
                item.decay.lying_since.get_or_insert(now);
            }
            None
        };
        self.each_decay(&mut stamp, CARRIED_CELSIUS, 1);
    }

    /// Lying on the ground, it decays the real time until `now` at
    /// `celsius`, counting from then on.
    pub fn settle_lying_decay(&mut self, now: u64, celsius: i32) -> Decayed {
        let mut passed = |item: &mut Item| {
            let since = item.decay.lying_since?;
            item.decay.lying_since = Some(since.max(now));
            Some(now.saturating_sub(since))
        };
        self.each_decay(&mut passed, celsius, 1)
    }
}

impl Inventory {
    /// Everything carried, worn and tied to the belt decays `secs` of playtime at
    /// `CARRIED_CELSIUS` (the bin's is left behind). What rots off a stack
    /// goes into free room in the same grid; what has none is left in
    /// `rotted`, for the server to drop at its player's feet.
    pub fn decay(&mut self, secs: u32, now: u64) -> Decayed {
        let carried = self.items.iter_mut().map(|placed| &mut placed.item);
        let mut decayed = (carried.chain(&mut self.worn).chain(&mut self.bag_slots))
            .fold(Decayed::default(), |decayed, item| {
                decayed.and(item.decay(secs, now, CARRIED_CELSIUS))
            });
        let rotted = std::mem::take(&mut decayed.rotted);
        decayed.rotted = self.place_rotted(rotted);
        decayed
    }
}
