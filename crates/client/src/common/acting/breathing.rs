//! A creature in sight drawing its breath or breathing it out (dragons plan
//! PR 2), for its model to act out and its throat to glow: from the server's
//! `BreathNews`, kept on the token's owner by `animation`, gone once over.

use bevy::prelude::*;
use shared::breath::BreathKind;

/// A breath, in seconds of the app's clock (`Time::elapsed_secs`): drawn from
/// `began` until `due`; then `out` once it comes out, or `ended` if it never
/// does.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Breathing {
    pub kind: BreathKind,
    /// Which mouth, 0 the first.
    pub mouth: u8,
    pub began: f32,
    pub due: f32,
    pub out: Option<f32>,
    pub ended: Option<f32>,
}

impl Breathing {
    /// How far it is drawn at `now`, from 0 to 1.
    pub fn drawn(&self, now: f32) -> f32 {
        ((now - self.began) / (self.due - self.began).max(0.01)).clamp(0.0, 1.0)
    }

    /// Whether it is still being drawn, to warn whoever is in its way.
    pub fn drawing(&self) -> bool {
        self.out.is_none() && self.ended.is_none()
    }
}
