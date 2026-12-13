//! `Think`: when a mob thinks next, and what it last saw and did. Never
//! saved: a mob loaded again thinks at once.

use shared::id::Id;

use super::super::brain::Thought;
use super::super::colony::Orders;
use super::glance::Glance;
use super::{Category, Intention, Wake};

/// A mob's thinking: kept on it, worked out as it goes.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Think {
    /// The tick it thinks at next, unless woken first.
    pub(super) next: u64,
    /// What woke it, if anything has since it last thought (the first reason).
    pub(super) woken: Option<Wake>,
    /// What woke it last time it thought, for Inspect.
    pub(super) why: Option<Wake>,
    /// What it saw at its last glance.
    pub(super) glance: Glance,
    /// What it thinks as, worked out the first time it thinks.
    pub(super) category: Option<Category>,
    /// How many times it has thought, to roll each wait.
    pub(super) thoughts: u32,
    /// The target it last found gone, so that wakes it once.
    pub(super) missing: Option<Id>,
    /// Someone it found no way to, and the tick it leaves them be until
    /// (`out_of_reach.rs`).
    pub(super) out_of_reach: Option<(Id, u64)>,
    /// What it did in its last turn (`Before::after`), for Inspect.
    pub(crate) acted: Option<Intention>,
    /// What its brain was told and said at its last think (`brain`).
    pub(crate) thought: Option<Thought>,
    /// Its colony's orders this tick, for a member of a hive (`colony`).
    pub(crate) orders: Option<Orders>,
}

impl Think {
    /// Something to think about now (the first reason is kept).
    pub(crate) fn wake(&mut self, why: Wake) {
        self.woken.get_or_insert(why);
    }

    /// What has woken it since it last thought, if anything.
    pub(crate) fn woken(&self) -> Option<Wake> {
        self.woken
    }

    /// How many times it has thought.
    pub(crate) fn thoughts(&self) -> u32 {
        self.thoughts
    }

    /// What it thinks as, once it has thought.
    pub(crate) fn category(&self) -> Option<Category> {
        self.category
    }

    /// What woke it last time it thought (`None`: its timer).
    #[cfg(feature = "debug-api")]
    pub(crate) fn why(&self) -> Option<Wake> {
        self.why
    }

    /// Whether it should think at `tick`.
    pub(super) fn due(&self, tick: u64) -> bool {
        self.woken.is_some() || tick >= self.next
    }

    /// It looked round and saw `now`: woken if that is sharper than before.
    pub(super) fn glanced(&mut self, now: Glance) {
        if self.glance.sharper(now) {
            self.wake(Wake::Sensed);
        }
        self.glance = now;
    }

    /// It thought at `tick`, and thinks again `wait` ticks on.
    pub(super) fn thought(&mut self, tick: u64, wait: u64) {
        self.why = self.woken.take();
        self.thoughts = self.thoughts.wrapping_add(1);
        self.next = tick + wait;
    }

    /// For Inspect: what it thinks as, how soon it thinks again from `tick`,
    /// and what last woke it.
    pub(crate) fn describe(&self, tick: u64) -> String {
        let category = self.category.map_or("not yet", Category::name);
        let why = self.why.map_or("its timer", Wake::name);
        let next = self.next.saturating_sub(tick);
        format!("Thinks as {category}: next in {next} ticks; last for {why}")
    }
}
