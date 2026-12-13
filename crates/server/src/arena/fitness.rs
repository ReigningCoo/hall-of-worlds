//! A bout's fitness: how enjoyable its tested mobs were to meet, not how
//! fit. True to their nature, a challenge kept in a band (an ordinary mob
//! loses most fair fights, but not at once), readable (not changing their
//! minds all the time), less for holding off unhurt, standing stuck and doing
//! the same thing all bout. Each part is out of 1000.

use super::bout::Bout;
use super::brain::Brain;
use super::breed::{breed_truth, passed};
use super::measure::measure;
use super::nature::nature;
use super::outcome::Ended;
use super::tally::Tally;

/// A bout's fitness, in parts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Score {
    pub nature: u32,
    pub challenge: u32,
    pub readable: u32,
    pub penalty: u32,
    /// The parts weighed together, less the penalty.
    pub total: u32,
}

/// Scores `bout`.
pub(super) fn score(bout: &Bout) -> (Score, Tally) {
    let tally = measure(bout);
    let kind = (bout.scenario.mobs.iter().find(|group| group.tested)).map(|group| group.kind);
    // Hives are true to their breed and caste rather than their race's drives.
    let hive = bout.scenario.brain == Brain::Hive;
    let nature = match (hive, kind) {
        (true, _) => breed_truth(bout),
        (false, Some(kind)) => nature(kind, &tally),
        (false, None) => 500,
    };
    let challenge = match (bout.scenario.fair, hive) {
        (true, _) => challenge(bout.ended, &tally),
        (false, true) => passed(bout),
        (false, false) => hunt_or_hide(bout.scenario.brain, &tally),
    };
    let readable = readable(&tally);
    let penalty = penalty(bout.scenario.brain, &tally);
    let weighed = (nature * 35 + challenge * 40 + readable * 25) / 100;
    let total = weighed.saturating_sub(penalty);
    let score = Score {
        nature,
        challenge,
        readable,
        penalty,
        total,
    };
    (score, tally)
}

/// A fair fight: the bots should mostly win, after 10 to 60 seconds, losing
/// a fifth to four fifths of their health.
fn challenge(ended: Ended, tally: &Tally) -> u32 {
    // Within the band scores it all, nothing at all or dying none of it.
    let off = tally.bot_harm.abs_diff(tally.bot_harm.clamp(200, 800));
    let harm = 1000u32.saturating_sub(off * 5);
    match ended {
        Ended::BotsWon => {
            let quick = (tally.seconds / 10.0).min(1.0);
            let slow = (60.0 / tally.seconds.max(1.0)).min(1.0);
            ((600.0 + 0.4 * harm as f32) * quick * slow) as u32
        }
        Ended::MobsWon => 350,
        Ended::Fled => 300,
        Ended::Timeout => 100,
    }
}

/// A scene with no fair fight: prey should live, predators should hunt.
fn hunt_or_hide(brain: Brain, tally: &Tally) -> u32 {
    match brain {
        Brain::Prey => tally.alive * 1000 / tally.tested.max(1),
        _ => (tally.others_killed * 400).min(1000),
    }
}

/// Fewer than two changes of mind a mob every 10 seconds is fine; more, and
/// going straight back to what it just left, read as dithering.
fn readable(tally: &Tally) -> u32 {
    let mob_tens = (tally.tested as f32 * tally.seconds / 10.0).max(0.1);
    let switches = tally.switches as f32 / mob_tens;
    let flips = tally.flip_flops as f32 / mob_tens;
    let lost = 150.0 * (switches - 2.0).max(0.0) + 250.0 * flips;
    (1000.0 - lost).max(0.0) as u32
}

/// Holding off unhurt (not for prey, nor hives, whose workers keep away by
/// breed: `breed_truth` judges them), standing stuck and doing one thing
/// nearly all the time.
fn penalty(brain: Brain, tally: &Tally) -> u32 {
    let kiting = match (brain, tally.near) {
        (Brain::Prey | Brain::Hive, _) | (_, 0) => 0,
        (_, near) => (tally.held_off * 1000 / near / 2).min(300),
    };
    let stuck = (tally.stuck * 40 / tally.tested.max(1)).min(300);
    let same = (tally.sameness().saturating_sub(850) * 2).min(300);
    kiting + stuck + same
}

#[cfg(test)]
mod tests;
