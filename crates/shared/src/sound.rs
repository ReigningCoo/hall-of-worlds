//! Sounds the server tells players of (sound effects plan PR 3): noises a
//! player hears but can't see where they came from, by class (`SoundClass`,
//! from `noise::Source`, or a free-form key for servers and mods), and who
//! listens for a player: themselves, and their own companions and group
//! members within `LISTEN_CELLS` (`listen`), the loudest of them deciding how
//! loud it is heard. What is in sight the client plays itself; the server
//! keeps no state of sound and checks nothing about it.

mod listen;

pub use listen::{LISTEN_CELLS, Listener, best_share, gather};

use serde::{Deserialize, Serialize};

use crate::noise::{Loudness, Noise, Source};
use crate::spot::{CELL_SPAN, Spot};

/// The longest a `SoundClass::Key` may be, in characters.
pub const MOST_KEY: usize = 64;

/// The key noisy work is heard by (`noise::Source::Work`).
pub const WORK_KEY: &str = "heard.work";
/// The key coins taken from a heap are heard by (`noise::Source::Coins`).
pub const COINS_KEY: &str = "heard.coins";

/// What a sound heard was (`noise::Source`), or a key of a server's or a
/// mod's own (`Key`, at most `MOST_KEY` characters).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SoundClass {
    Footsteps,
    /// A blow, as loud as its weapon.
    Blow(Loudness),
    Spell,
    Door,
    DoorKicked,
    Call,
    Shot,
    Impact,
    Trap,
    /// A sound effect key, played as it is (dotted, as `heard.bell`).
    Key(String),
}

impl SoundClass {
    /// The class of `noise`: a blow by how far it carries.
    pub fn of(noise: &Noise) -> Self {
        match noise.source {
            Source::Footsteps => Self::Footsteps,
            Source::Blow => Self::Blow(blow_loudness(noise.loudness)),
            Source::Spell => Self::Spell,
            Source::Door => Self::Door,
            Source::DoorKicked => Self::DoorKicked,
            Source::Call => Self::Call,
            Source::Shot => Self::Shot,
            Source::Impact => Self::Impact,
            Source::Trap => Self::Trap,
            Source::Work => Self::Key(WORK_KEY.to_owned()),
            Source::Coins => Self::Key(COINS_KEY.to_owned()),
        }
    }

    /// A key of a server's or a mod's own; none if empty or too long.
    pub fn key(key: &str) -> Option<Self> {
        let class = Self::Key(key.to_owned());
        class.is_fit().then_some(class)
    }

    /// Whether it may be played: a key not empty and no longer than
    /// `MOST_KEY` (a client checks what it is sent).
    pub fn is_fit(&self) -> bool {
        match self {
            Self::Key(key) => !key.is_empty() && key.chars().count() <= MOST_KEY,
            _ => true,
        }
    }
}

/// The loudness of a blow carrying `units` (`Noise::blow`): the loudest whose
/// cells it reaches.
fn blow_loudness(units: u32) -> Loudness {
    let cells = units / CELL_SPAN as u32;
    [Loudness::Loud, Loudness::Ordinary, Loudness::Quiet]
        .into_iter()
        .find(|loudness| cells >= loudness.blow_cells())
        .unwrap_or(Loudness::Silent)
}

/// A sound a player heard but couldn't see made: what, where (in units on
/// their level) and how loud it was heard, per mille (the loudest any of
/// their listeners heard it: `best_share`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SoundNews {
    pub class: SoundClass,
    pub at: Spot,
    pub loudness: u16,
}

#[cfg(test)]
mod tests;
