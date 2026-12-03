//! A tanning as both sides check it: the hide, what goes in with it, the
//! tannage, the leather's weight, the wait, and how many of each item the
//! Vat takes.

use super::agent::grams_each;
use super::{Agent, TanHide, tannage, wait_minutes, yield_percent};
use crate::item::Item;
use crate::material::Material;

/// A tanning asked for: a hide and what goes in with it.
#[derive(Clone, Copy, Debug)]
pub struct Tanning<'a> {
    pub hide: &'a Item,
    /// Everything going in with it, each stack once.
    pub agents: &'a [&'a Item],
    /// Parchment rather than Rawhide, when limed with Ash.
    pub parchment: bool,
    /// Whether the hide has rotted (`hide_rotten` of its clock, the
    /// server's to keep).
    pub rotten: bool,
}

/// Why a tanning can't go ahead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TanRefused {
    /// The hide isn't one (or from no animal with a hide).
    NotHide,
    Rotten,
    /// The item at this place among the agents goes into no tanning.
    NotAgent(usize),
    /// What went in makes no tannage (or Parchment asked without Ash).
    Mixture,
    /// Alum alone keeps hair: only on a pelt.
    NotPelt,
    /// Too little of this for the hide's weight.
    TooLittle(Agent),
}

/// How many of the stack at `index` among the agents the Vat takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Taken {
    pub index: usize,
    pub count: u32,
}

/// A tanning that can go ahead.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TanChecked {
    pub hide: TanHide,
    pub tannage: Material,
    /// What the leather will weigh, in grams.
    pub grams: u32,
    /// How long it soaks, in game minutes.
    pub wait: u64,
    /// What is taken of each stack going in: just enough, in the agents'
    /// order (a brain or fat whole).
    pub taken: Vec<Taken>,
}

impl Tanning<'_> {
    /// Checks it, in this order: the hide, its rot, each agent, the
    /// mixture, then the amounts.
    pub fn check(&self) -> Result<TanChecked, TanRefused> {
        let hide = TanHide::of(self.hide).ok_or(TanRefused::NotHide)?;
        if self.rotten {
            return Err(TanRefused::Rotten);
        }
        let mut kinds = Vec::new();
        for (index, item) in self.agents.iter().enumerate() {
            kinds.push(Agent::of(item).ok_or(TanRefused::NotAgent(index))?);
        }
        let made = tannage(hide.cure, &kinds, self.parchment)?;
        let mut taken = Vec::new();
        let mut wanted: Vec<Agent> = kinds.clone();
        wanted.sort();
        wanted.dedup();
        for agent in wanted {
            let mut left = agent.needed(hide.grams);
            for (index, item) in self.agents.iter().enumerate() {
                if kinds[index] != agent || left == 0 {
                    continue;
                }
                let each = grams_each(item);
                let count = left.div_ceil(each).min(item.count);
                left = left.saturating_sub(count.saturating_mul(each));
                taken.push(Taken { index, count });
            }
            if left > 0 {
                return Err(TanRefused::TooLittle(agent));
            }
        }
        taken.sort_by_key(|taken| taken.index);
        let grams = (u64::from(hide.grams) * u64::from(yield_percent(made)) / 100).max(1) as u32;
        Ok(TanChecked {
            hide,
            tannage: made,
            grams,
            wait: wait_minutes(made),
            taken,
        })
    }
}
