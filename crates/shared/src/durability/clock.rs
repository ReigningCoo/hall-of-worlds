//! Decay's clock (durability plan PR 2): as yeast's, casks' and resting
//! food's, playtime while carried and real time on the ground, each second
//! counted at the pace its warmth gives (`food::warmth_percent`) for what
//! rots. The server lets carried time pass as it counts playtime, stamps
//! what is put down, and settles what lies in a player's reach.

use serde::{Deserialize, Serialize};

use super::preserve::lifetime;
use super::spoiled::spoil;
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
/// telling.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Decayed {
    /// Something spoiled into its spoiled form.
    pub spoiled: bool,
    /// Something's time left passed a whole hour, which its popup shows.
    pub hour_passed: bool,
}

impl Decayed {
    /// Whether anything changed that its player sees.
    pub fn seen(self) -> bool {
        self.spoiled || self.hour_passed
    }

    fn and(self, other: Self) -> Self {
        Self {
            spoiled: self.spoiled || other.spoiled,
            hour_passed: self.hour_passed || other.hour_passed,
        }
    }
}

/// Lets `secs` pass for one item (not what is on or in it) at `celsius`.
fn pass(item: &mut Item, secs: u64, celsius: i32) -> Decayed {
    let Some(life) = lifetime(item) else {
        return Decayed::default();
    };
    let pace = match life.warmth {
        true => u64::from(warmth_percent(celsius)),
        false => 100,
    };
    let full = u64::from(super::FULL);
    let per = life.seconds.max(1) * 100;
    let left_hours = |now: u16| u64::from(now) * life.seconds / full / HOUR;
    let before = left_hours(item.condition.now);
    item.decay.part = (item.decay.part).saturating_add(secs.saturating_mul(pace * full));
    let gone = (item.decay.part / per).min(full) as u16;
    item.decay.part %= per;
    let condition = &mut item.condition;
    condition.now = condition.now.saturating_sub(gone);
    condition.ceiling = condition.ceiling.saturating_sub(gone);
    Decayed {
        spoiled: false,
        hour_passed: left_hours(item.condition.now) != before,
    }
}

impl Item {
    /// Every stack in it: itself with those on it, then those inside, each
    /// let `secs` pass (or, lying, the time until `now`) by `passed`; a
    /// stack reaching 0% spoils whole.
    fn each_decay(
        &mut self,
        passed: &mut impl FnMut(&mut Item) -> Option<u64>,
        celsius: i32,
    ) -> Decayed {
        let mut decayed = Decayed::default();
        if let Some(secs) = passed(self) {
            decayed = pass(self, secs, celsius);
        }
        for member in &mut self.above {
            if let Some(secs) = passed(member) {
                decayed = decayed.and(pass(member, secs, celsius));
            }
        }
        let gone = self
            .members()
            .any(|m| m.condition.is_broken() && lifetime(m).is_some());
        if gone {
            spoil(self);
            decayed.spoiled = true;
        }
        for placed in &mut self.contents {
            decayed = decayed.and(placed.item.each_decay(passed, celsius));
        }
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
        self.each_decay(&mut passed, celsius)
    }

    /// Put on the ground at `now`: its clock runs in real time.
    pub fn lay_decay_down(&mut self, now: u64) {
        let mut stamp = |item: &mut Item| {
            if super::decay_rule(item).is_some() {
                item.decay.lying_since.get_or_insert(now);
            }
            None
        };
        self.each_decay(&mut stamp, CARRIED_CELSIUS);
    }

    /// Lying on the ground, it decays the real time until `now` at
    /// `celsius`, counting from then on.
    pub fn settle_lying_decay(&mut self, now: u64, celsius: i32) -> Decayed {
        let mut passed = |item: &mut Item| {
            let since = item.decay.lying_since?;
            item.decay.lying_since = Some(since.max(now));
            Some(now.saturating_sub(since))
        };
        self.each_decay(&mut passed, celsius)
    }
}

impl Inventory {
    /// Everything carried and worn decays `secs` of playtime at
    /// `CARRIED_CELSIUS` (the bin's is left behind).
    pub fn decay(&mut self, secs: u32, now: u64) -> Decayed {
        let carried = self.items.iter_mut().map(|placed| &mut placed.item);
        (carried.chain(self.worn.iter_mut())).fold(Decayed::default(), |decayed, item| {
            decayed.and(item.decay(secs, now, CARRIED_CELSIUS))
        })
    }
}
