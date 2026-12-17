//! Training a pet in tricks (companions plan PR 9): sessions of a few
//! seconds beside it, each bringing one trick nearer to learned by the
//! owner's Training (Social › Animals › Training) and the pet's Intellect,
//! practising Training; how many tricks a pet can ever learn, by its
//! Intellect. The server runs the session; the client shows its bar and
//! greys what can't be trained by the same rules.

use serde::{Deserialize, Serialize};

use super::{Companion, CompanionKind, CompanionRefusal, Trick};
use crate::lang::{Args, Lang, RenderError};

/// Training's path in the skill tree.
pub const TRAINING: &str = "social/animals/training";

/// How long a session takes, in seconds.
pub const TRAIN_SECONDS: u64 = 10;

/// How far from its owner a pet may be for a session, in cells: beside them.
pub const TRAIN_REACH: i64 = 2;

/// Progress at which a trick is learned.
pub const LEARNED: u8 = 100;

/// Practice a session gives Training.
pub const TRAIN_PRACTICE: u32 = 20;

/// How many tricks a pet of this Intellect can ever learn: one a 10
/// Intellect, at least 1, at most 4 (Claude's guess: a chicken (15) one, a
/// horse (35) three, a wolf (40) all four).
pub fn tricks_most(intellect: u16) -> usize {
    usize::from(intellect / 10).clamp(1, Trick::ALL.len())
}

/// Progress one session brings, by the trainer's Training check (a whole
/// percentage) and the pet's Intellect: 10 + a quarter of each, 5 to 50
/// (Claude's guess: 5 or 6 sessions at first, 2 or 3 at full skill).
pub fn session_gain(training: u32, intellect: u16) -> u8 {
    let gain = 10 + training / 4 + u32::from(intellect) / 4;
    gain.clamp(5, 50) as u8
}

/// What came of a session.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Trained {
    /// Nearer: how far along it is now, of `LEARNED`.
    Progress(u8),
    /// Learned: now an order.
    Learned,
    /// Broken off: the pet or its owner moved away, or it was knocked out.
    Interrupted,
}

impl Trained {
    /// Its message in `companion.ftl`.
    pub fn key(self) -> &'static str {
        match self {
            Self::Progress(_) => "companion-trained-progress",
            Self::Learned => "companion-trained-learned",
            Self::Interrupted => "companion-trained-interrupted",
        }
    }

    /// What it says of the pet called `name` learning `trick`.
    pub fn text(self, name: &str, trick: Trick, lang: &Lang) -> Result<String, RenderError> {
        let done = match self {
            Self::Progress(done) => done,
            _ => LEARNED,
        };
        let args = (Args::new().name("name", name))
            .text("trick", trick.doing())
            .count("done", i64::from(done));
        lang.render(self.key(), &args)
    }
}

impl Companion {
    /// How far along a trick not yet learned is, of `LEARNED` (`LEARNED`
    /// once learned).
    pub fn progress(&self, trick: Trick) -> u8 {
        if self.knows(trick) {
            return LEARNED;
        }
        (self.training.iter())
            .find(|(one, _)| *one == trick)
            .map_or(0, |(_, done)| *done)
    }

    /// Whether this pet, of `intellect`, may have a session in `trick`.
    pub fn may_train(&self, trick: Trick, intellect: u16) -> Result<(), CompanionRefusal> {
        if self.kind != CompanionKind::Pet {
            return Err(CompanionRefusal::NotPet);
        }
        if self.knows(trick) {
            return Err(CompanionRefusal::KnowsTrick);
        }
        let most = tricks_most(intellect);
        if self.tricks.len() >= most {
            return Err(CompanionRefusal::TooManyTricks { most: most as u8 });
        }
        Ok(())
    }

    /// A session in `trick` brought `gain`: learned once it reaches
    /// `LEARNED` (then forgotten from `training`).
    pub fn train(&mut self, trick: Trick, gain: u8) -> Trained {
        let done = self.progress(trick).saturating_add(gain).min(LEARNED);
        self.training.retain(|(one, _)| *one != trick);
        if done < LEARNED {
            self.training.push((trick, done));
            self.training.sort();
            return Trained::Progress(done);
        }
        self.learn(trick);
        Trained::Learned
    }

    /// Takes up a trick it knows as its order now, or none: Guard spot and
    /// Scout take it from its owner, Fetch coins and Search go along with
    /// following.
    pub fn take_up(&mut self, trick: Option<Trick>) -> Result<(), CompanionRefusal> {
        if let Some(trick) = trick
            && !self.knows(trick)
        {
            return Err(CompanionRefusal::UnknownTrick);
        }
        self.trick = trick;
        Ok(())
    }
}
