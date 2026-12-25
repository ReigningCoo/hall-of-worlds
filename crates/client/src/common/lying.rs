//! A model lying on its side rather than standing: a body (`butcher`), set
//! by its owner and drawn by `view3d`; the token of someone who has just
//! died (`Fallen`, from `entities`, which `butcher` takes over); and things
//! going away gently (`Vanishing`). Lying in a bed is `lying/abed.rs`.

use bevy::prelude::*;
use shared::id::Id;

mod abed;

pub use abed::{Abed, BED_TOP_SHARE};

/// Its owner's `TokenModel` is drawn lying on its right side, its back
/// towards the way it faces' right, its length along its heading. In the
/// model's millimetres: `lift` raises it so its lowest point lies on the
/// ground, `shift` moves it sideways so it lies over its place, and `thick`
/// is how high it then reaches, for clicks. With `fell`, the app's time it died, it
/// collapses onto its side over `COLLAPSE_SECONDS` from then (`animation`
/// buckles it, `view3d` tips it over).
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Lying {
    pub lift: f32,
    pub shift: f32,
    pub thick: f32,
    /// Not tipped over at all: a snake, which turns over along its own length instead.
    pub flat: bool,
    pub fell: Option<f32>,
}

/// How long a collapse takes, in seconds (combat feedback plan PR 6).
pub const COLLAPSE_SECONDS: f32 = 0.6;

impl Lying {
    /// How far through its collapse it is at `now` (the app's seconds): 0
    /// standing, 1 lying; 1 for one that never fell.
    pub fn fallen(&self, now: f32) -> f32 {
        self.fell.map_or(1.0, |fell| {
            ((now - fell) / COLLAPSE_SECONDS).clamp(0.0, 1.0)
        })
    }
}

/// On the token of a creature that has just died, as `entities` lets it go
/// (`ServerMessage::EntityGone { died: true }`): its id, and the app's time
/// it died. No longer anyone `entities` knows; `butcher` lays it down and
/// keeps it as the body the server then tells of, or lets it vanish.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Fallen {
    pub id: Id,
    pub since: f32,
}

/// On the token of a companion knocked out (`EntityLook::companion`'s `out`):
/// laid down by `butcher` as a body is, collapsing from `fell` (the app's
/// time) when it was seen standing first. Seen up again, its token is told
/// afresh, standing.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct KnockedOut {
    pub fell: Option<f32>,
}

/// Going away from the app's time `since`, then despawned by whoever added it
/// (a body, a bag): shrinking into the ground over `VANISH_SECONDS`, or if it
/// `fades` (a void creature's body), fading out where it lies over
/// `FADE_SECONDS`.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Vanishing {
    pub since: f32,
    pub fades: bool,
}

/// How long shrinking away takes, in seconds.
pub const VANISH_SECONDS: f32 = 0.5;

/// How long fading out takes, in seconds.
pub const FADE_SECONDS: f32 = 4.0;

impl Vanishing {
    /// Shrinking away from `now`.
    pub fn shrinking(now: f32) -> Self {
        Self {
            since: now,
            fades: false,
        }
    }

    /// A body going from `now`: fading if a void creature's (`VoidSkin`).
    pub fn body(now: f32, void: bool) -> Self {
        Self {
            since: now,
            fades: void,
        }
    }

    /// How much of it is left at `now`: 1 to 0, eased; `None` once gone.
    pub fn left(&self, now: f32) -> Option<f32> {
        let takes = if self.fades {
            FADE_SECONDS
        } else {
            VANISH_SECONDS
        };
        let share = (now - self.since) / takes;
        (share < 1.0).then(|| {
            let share = share.max(0.0);
            1.0 - share * share * (3.0 - 2.0 * share)
        })
    }
}

#[cfg(test)]
mod tests;
