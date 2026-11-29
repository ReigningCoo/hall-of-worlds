//! Progress bars for anything taking a while: what a module asks of the
//! `progress` module, which shows them stacked under the bar of timed effects.
//! See `docs/context/client/progress.md`.

use bevy::prelude::*;

/// How full a bar is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ProgressFill {
    /// Filling by itself from `started` to `ends` (`Time` seconds, so it
    /// stops while single player is paused), finishing when full.
    Timed { started: f64, ends: f64 },
    /// As full as its owner says (0 to 1), until they finish it.
    Share(f32),
}

// Not used outside the debug API until the action feedback plan's PR 3; the
// `allow` goes then.
#[allow(dead_code)]
impl ProgressFill {
    /// Filling by itself over `seconds` from `now`.
    pub fn timed(now: f64, seconds: f64) -> Self {
        Self::Timed {
            started: now,
            ends: now + seconds,
        }
    }
}

/// A bar asked for, by its key (any words its owner chooses, such as
/// `"dressing"`; one bar a key). Read by `progress`. Only `Open` is used
/// outside the debug API until the action feedback plan's PR 3; the `allow`
/// goes then.
#[allow(dead_code)]
#[derive(Message, Clone, Debug, PartialEq)]
pub enum ProgressAsk {
    /// Opens a bar saying what is being done ("Changing clothes"), at the
    /// bottom of the stack; or, open already, changes its words and fill in
    /// its place (brought back if it was fading).
    Open {
        key: String,
        text: String,
        fill: ProgressFill,
    },
    /// Makes an open bar this full.
    Fill { key: String, share: f32 },
    /// Done: the bar shows full, fades out over a second and goes, and those
    /// below slide up.
    Finish(String),
    /// Called off: the bar fades out and goes as it is.
    Cancel(String),
}

impl ProgressAsk {
    /// Opens (or changes) `key`'s bar.
    pub fn open(key: &str, text: impl Into<String>, fill: ProgressFill) -> Self {
        Self::Open {
            key: key.to_owned(),
            text: text.into(),
            fill,
        }
    }
}

/// How much room the bars take below the bar of timed effects, in interface
/// pixels, as they show now (sliding too): 0 with none. `notices` goes below.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct ProgressStack(pub f32);
