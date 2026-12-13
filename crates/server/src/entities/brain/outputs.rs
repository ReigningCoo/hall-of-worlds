//! A brain's outputs: one score per intention (`SLOTS`), and how they score
//! a mob's options, with a little noise to break ties.

use shared::id::Id;

use super::super::choice::Scored;
use super::super::think::Intention;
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
    /// Scores each of `options` the brain has an intention for by its output,
    /// plus noise; any it has none for keeps its hand-written score.
    pub(crate) fn rescore(&self, options: &mut [Scored]) {
        for (index, option) in options.iter_mut().enumerate() {
            let Some(intention) = Intention::of_choice(option.choice) else {
                continue;
            };
            option.score = self.scores[slot(intention)] + self.noise(index);
        }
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
