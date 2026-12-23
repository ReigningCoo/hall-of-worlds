//! Which way the shadows fall and how strongly, eased as the light changes
//! each game hour.

use bevy::prelude::*;

/// The longest a shadow gets, in heights of what throws it (owner,
/// 2026-12-21): a lower sun is drawn as if this high.
const LONGEST: f32 = 2.5;

/// How long the strength takes to change all the way, in seconds.
const EASE_SECONDS: f32 = 1.0;
/// How quickly the way turns: this share of what is left each second, over
/// and over (about all of it in `EASE_SECONDS`).
const TURN_RATE: f32 = 4.0;
/// Closer than this (radians), it is there.
const THERE: f32 = 0.002;
/// Further than this (radians), another sun or moon has become the
/// brightest: the shadows fade out and in again rather than sweep round.
const ANOTHER: f32 = 0.6;

/// The way towards the light to throw shadows by: its true compass
/// direction, raised if it is so low they would be longer than `LONGEST`.
pub(super) fn capped(towards: Vec3) -> Vec3 {
    let along = Vec2::new(towards.x, towards.z).length();
    let up = towards.y.max(along / LONGEST);
    Vec3::new(towards.x, up, towards.z)
        .try_normalize()
        .unwrap_or(Vec3::Y)
}

/// The shadows drawn: towards the light, and the light they take away.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Falling {
    pub(super) towards: Vec3,
    pub(super) taken: Vec3,
}

impl Default for Falling {
    fn default() -> Self {
        Self {
            towards: Vec3::Y,
            taken: Vec3::ZERO,
        }
    }
}

impl Falling {
    /// `seconds` nearer to `wanted`.
    pub(super) fn eased(self, wanted: Self, seconds: f32) -> Self {
        // Unseen, it may turn at once.
        let start = match self.taken == Vec3::ZERO {
            true => wanted.towards,
            false => self.towards,
        };
        let left = start.angle_between(wanted.towards);
        let (towards, taken) = if left > ANOTHER {
            (start, Vec3::ZERO)
        } else if left < THERE {
            (wanted.towards, wanted.taken)
        } else {
            let share = 1.0 - (-TURN_RATE * seconds).exp();
            let turned = start.lerp(wanted.towards, share).normalize();
            (turned, wanted.taken)
        };
        let most = Vec3::splat(seconds / EASE_SECONDS);
        Self {
            towards,
            taken: self.taken + (taken - self.taken).clamp(-most, most),
        }
    }
}

#[cfg(test)]
mod tests;
