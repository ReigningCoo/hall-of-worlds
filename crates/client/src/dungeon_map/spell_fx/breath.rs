//! Breath drawn (dragons plan PR 2): the throat glowing brighter and brighter
//! in its colour while it is drawn (`throat.rs`), all that tells which breath
//! is coming, then the breath itself filling its cone from the mouth
//! (`out.rs`), both lighting what is round them. The model's part is
//! `animation`'s.

mod blown;
#[cfg(feature = "debug-api")]
pub(crate) mod debug_api;
mod out;
mod sprite;
mod throat;

use bevy::prelude::*;
use shared::breath::BreathKind;

pub(crate) use blown::{Blown, blow_puffs};
pub(crate) use out::{BreathsOut, breathe_out, take_breaths};
pub(crate) use sprite::{face_camera, make_pictures};
pub(crate) use throat::{glow_throats, hang_glows, keep_to_necks};

/// How a breath looks.
struct Looks {
    /// Its throat's glow, linear.
    glow: LinearRgba,
    /// The light it gives what is round it.
    light: LinearRgba,
    /// Its puffs' colours at the mouth and at their furthest: added onto the
    /// scene, or for a mist laid over it by their alpha.
    near: LinearRgba,
    far: LinearRgba,
    /// Laid over the scene rather than added to it.
    mist: bool,
}

/// How `kind` looks. First guesses, judged in the game.
fn looks(kind: BreathKind) -> Looks {
    let rgb = LinearRgba::rgb;
    let mist = LinearRgba::new;
    match kind {
        BreathKind::Fire => Looks {
            glow: rgb(2.2, 0.55, 0.06),
            light: rgb(0.8, 0.42, 0.16),
            near: rgb(0.7, 0.27, 0.04),
            far: rgb(0.32, 0.04, 0.004),
            mist: false,
        },
        BreathKind::Cold => Looks {
            glow: rgb(0.5, 1.4, 2.6),
            light: rgb(0.25, 0.45, 0.75),
            near: rgb(0.2, 0.36, 0.55),
            far: rgb(0.03, 0.13, 0.34),
            mist: false,
        },
        BreathKind::Steam => Looks {
            glow: rgb(1.4, 1.35, 1.3),
            light: rgb(0.25, 0.25, 0.25),
            near: mist(1.0, 1.0, 1.0, 0.45),
            far: mist(0.75, 0.78, 0.82, 0.3),
            mist: true,
        },
        BreathKind::Poison => Looks {
            glow: rgb(0.45, 1.6, 0.08),
            light: rgb(0.25, 0.5, 0.1),
            near: mist(0.3, 0.62, 0.03, 0.5),
            far: mist(0.08, 0.2, 0.015, 0.32),
            mist: true,
        },
    }
}
