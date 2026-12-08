//! Each model's stride (`Walker`, on its `view3d::ModelAnchor`): how far through its
//! walk it is, moved on by how far the model went this frame, not by time, so feet
//! keep to the ground at any speed, the player's and everyone else's alike.

use bevy::prelude::*;

use super::gait::step::stride_length;

/// How quickly the pace follows changes of speed, in seconds; slower when tokens
/// jump from cell to cell (Reduce Motion), so they walk on between jumps.
const PACE_SECONDS: f32 = 0.15;
const JUMPING_PACE_SECONDS: f32 = 0.6;
/// How long walking takes to start or ease back to standing, in seconds.
const EASE_SECONDS: f32 = 0.25;
/// Slower than this, in leg lengths a second, counts as standing.
const STILL_PACE: f32 = 0.15;
/// Leg lengths a second from which four legs trot rather than walk.
pub(super) const TROT_PACE: f32 = 1.6;
/// A move longer than this in one frame, in millimetres or leg lengths, whichever
/// is more, is a jump (a teleport, a new level), not a stride.
const JUMP_MM: f32 = 4000.0;
const JUMP_REACHES: f32 = 6.0;

/// A model's walk, kept on its anchor.
#[derive(Component, Clone, Debug)]
pub(super) struct Walker {
    /// Where its token stood and which way it faced last frame (world units,
    /// radians), if it was seen.
    last: Option<(Vec3, f32)>,
    /// How far through its stride, in strides (only the part after the point
    /// matters).
    pub phase: f32,
    /// Its speed, eased, in leg lengths a second.
    pub pace: f32,
    /// How much it is walking: 0 standing, 1 walking, between while it starts or stops.
    pub moving: f32,
    /// How much it trots rather than walks (for four legs): 0 to 1.
    pub trot: f32,
    /// Its own offset for idle motion, so a crowd doesn't breathe together.
    pub seed: f32,
}

impl Walker {
    pub fn new(seed: f32) -> Self {
        Self {
            last: None,
            phase: 0.0,
            pace: 0.0,
            moving: 0.0,
            trot: 0.0,
            seed,
        }
    }

    /// Moves the stride on for the frame: `at` is where the token stands now (world
    /// units), `angle` which way the model faces, `scale` world units a millimetre,
    /// `reach` the legs' (`Body::reach`), `seconds` the frame's time. Turning on the
    /// spot takes small steps. `jumping`: tokens move a cell at a time (Reduce Motion).
    pub fn advance(
        &mut self,
        at: Vec3,
        angle: f32,
        scale: f32,
        reach: f32,
        seconds: f32,
        jumping: bool,
    ) {
        let reach = reach.max(1.0);
        let (moved, turned) = match self.last.replace((at, angle)) {
            Some((was, was_angle)) => {
                let flat = Vec2::new(at.x - was.x, at.z - was.z).length() / scale;
                let turned = shortest(angle - was_angle).abs();
                (flat, turned)
            }
            None => (0.0, 0.0),
        };
        if moved > JUMP_MM.max(JUMP_REACHES * reach) || seconds <= 0.0 {
            return;
        }
        // Turning in place shuffles round on a small circle.
        let shuffled = turned * reach * 0.35;
        let travelled = moved.max(shuffled);
        let now = travelled / reach / seconds;
        let easing = if jumping {
            JUMPING_PACE_SECONDS
        } else {
            PACE_SECONDS
        };
        let follow = 1.0 - (-seconds / easing).exp();
        self.pace += (now - self.pace) * follow;
        let wanted = if self.pace > STILL_PACE { 1.0 } else { 0.0 };
        self.moving = step_towards(self.moving, wanted, seconds / EASE_SECONDS);
        let trotting = if self.pace > TROT_PACE { 1.0 } else { 0.0 };
        self.trot = step_towards(self.trot, trotting, seconds / EASE_SECONDS);
        let stride = stride_length(reach, self.pace.max(STILL_PACE));
        self.phase = (self.phase + travelled / stride).rem_euclid(1.0);
    }

    /// Holds the stride at a phase and pace (leg lengths a second) for screenshots.
    pub fn freeze(&mut self, phase: f32, pace: f32) {
        self.phase = phase.rem_euclid(1.0);
        self.pace = pace;
        self.moving = 1.0;
        self.trot = if pace > TROT_PACE { 1.0 } else { 0.0 };
    }
}

fn step_towards(from: f32, to: f32, most: f32) -> f32 {
    from + (to - from).clamp(-most, most)
}

/// An angle brought into -π to π: the short way round.
fn shortest(angle: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    (angle + PI).rem_euclid(TAU) - PI
}

#[cfg(test)]
mod tests;
