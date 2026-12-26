//! A creature's breath as seen (dragons plan PR 2): for `ServerMessage::Breath`,
//! told to everyone who sees whoever breathes, so its throat glows while there
//! is still time to step aside, and then the breath itself is drawn.

use serde::{Deserialize, Serialize};

use crate::breath::BreathKind;
use crate::id::Id;
use crate::spot::Spot;

/// What a breath just did.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BreathNews {
    /// Being drawn, from this mouth (0 the first), to come out in `millis`:
    /// told as it begins, or as whoever draws it comes into sight, or again
    /// when it is put off.
    Begun {
        who: Id,
        mouth: u8,
        kind: BreathKind,
        millis: u32,
    },
    /// Out: from `from`, along lines spread across it to `ends`
    /// (`breath::Cone::ends`), those out of the player's sight left out.
    Out {
        who: Id,
        mouth: u8,
        kind: BreathKind,
        from: Spot,
        ends: Vec<Spot>,
    },
    /// No longer being drawn: out, or never to be.
    Over(Id),
}
