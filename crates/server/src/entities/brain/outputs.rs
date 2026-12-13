//! A brain's outputs: one score per intention (`SLOTS`), and how they score
//! a mob's options, with a little noise to break ties.

use shared::id::Id;

use super::super::choice::Scored;
use super::super::think::Intention;
use super::net::OUTPUT_MOST;
use super::personality::FULL;

/// How many outputs a brain gives.
pub(crate) const OUTPUTS: usize = 13;

/// The intention each output scores, in order (`Cast` for every role).
pub(crate) const SLOTS: [Intention; OUTPUTS] = [
    Intention::Approach,
    Intention::Circle,
    Intention::KeepRange,
    Intention::BackOff,
    Intention::Gather,
    Intention::Shadow,
    Intention::Retreat,
    Intention::Charge,
    Intention::BreakOut,
    Intention::Cast(shared::grimoire::Role::Harm),
    Intention::Drink,
    Intention::Take,
    Intention::SwapWeapon,
];
/// A brain moves a hand-written score by at most this either way: about the
/// gaps between the hand-written scores (attack 50 to 100, approach 40, keep
/// away 60), enough to reorder close options or rule out a weak one, not to
/// turn an angry mob peaceful.
pub(crate) const ADJUST_MOST: i32 = 50;
/// Noise on a score is at most ± this, for a mob of no cunning; a fully
/// cunning one has none.
pub(crate) const NOISE: i32 = 4;

/// Which output scores `intention`.
pub(crate) fn slot(intention: Intention) -> usize {
    match intention {
        Intention::Cast(_) => 9,
        other => (SLOTS.iter())
            .position(|&one| one == other)
            .expect("every intention but Cast has its own slot"),
    }
}

/// A brain's scores for one think, and what its noise is rolled from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Judged {
    pub scores: [i32; OUTPUTS],
    /// The mob and how many times it has thought: each think rolls anew.
    pub roll: (Id, u32),
    pub cunning: i16,
}

impl Judged {
    /// Adjusts each of `options` the brain has an intention for: its
    /// hand-written score moved by the brain's output, scaled to at most
    /// ±`ADJUST_MOST`, plus noise; one moved below 0 is dropped, the brain's
    /// way of saying not to (so a deer that isn't afraid carries on grazing).
    /// The hand-written scores stay the base, so what the brain never met in
    /// training still goes by the rules (mob combat abilities plan PR 11).
    /// Options it has no intention for (casts) keep their hand-written score.
    pub(crate) fn adjust(&self, options: &mut Vec<Scored>) {
        let mut index = 0;
        options.retain_mut(|option| {
            index += 1;
            let Some(intention) = Intention::of_choice(option.choice) else {
                return true;
            };
            let moved = option.score + self.moved(intention);
            option.score = moved + self.noise(index - 1);
            moved >= 0
        });
    }

    /// How far the brain moves `intention`'s hand-written score.
    pub(crate) fn moved(&self, intention: Intention) -> i32 {
        let output = i64::from(self.scores[slot(intention)]);
        (output * i64::from(ADJUST_MOST) / OUTPUT_MOST) as i32
    }

    /// The noise on the option at `index`, smaller the more cunning.
    fn noise(&self, index: usize) -> i32 {
        let most = NOISE * i32::from(FULL - self.cunning) / i32::from(FULL);
        if most == 0 {
            return 0;
        }
        let (id, thoughts) = self.roll;
        let roll = id.seed().derive("brain noise");
        let roll = roll.at(&[i64::from(thoughts), index as i64]);
        (roll % (2 * most as u64 + 1)) as i32 - most
    }
}
