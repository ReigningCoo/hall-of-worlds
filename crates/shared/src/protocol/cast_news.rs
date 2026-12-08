//! A cast as seen (animation plan PR 5): for `ServerMessage::Cast`, told to
//! the caster (`who` `None`) and everyone who sees them, so each client acts
//! out the gestures as the server resolves the steps.

use serde::{Deserialize, Serialize};

use crate::spell::Beat;

/// What a cast just did.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CastNews {
    /// Begun (with `AbilityStarted` for Magic): the spell's beats
    /// (`spell::beats`), to wind up towards the first.
    Begun(Vec<Beat>),
    /// The beat at this place in them has just resolved (a missile launched).
    Beat(u8),
    /// Over: done, stopped or fizzled.
    Over,
}
