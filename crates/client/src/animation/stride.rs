//! Each model's stride (`Walker`, on its `view3d::ModelAnchor`): how far through its
//! walk it is, moved on by how far the model went this frame, not by time, so feet
//! keep to the ground at any speed, the player's and everyone else's alike.

use bevy::prelude::*;

use super::gait::settle::Settle;
use super::gait::step::{stride_length, stride_shape};

/// How quickly the pace follows changes of speed, in seconds; slower when tokens
/// jump from cell to cell (Reduce Motion), so they walk on between jumps.
const PACE_SECONDS: f32 = 0.15;
const JUMPING_PACE_SECONDS: f32 = 0.6;
/// How long walking takes to start or ease back to standing, in seconds.
const EASE_SECONDS: f32 = 0.25;
/// Slower than this, in leg lengths a second, counts as standing.
const STILL_PACE: f32 = 0.15;
/// How long a token must keep still to have stopped, in seconds: a frame or two
/// without moving doesn't stop a walk.
const STOP_SECONDS: f32 = 0.1;
/// How long sneaking's crouch takes to come in or go, in seconds.
const SNEAK_SECONDS: f32 = 0.3;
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
    /// How much it crouches to sneak: 0 to 1, eased (`sneak_towards`).
    pub sneak: f32,
    /// Settling once it has stopped (or standing settled): its legs step back
    /// under it rather than slide; none while walking.
    pub settle: Option<Settle>,
    /// Each leg's sine and lift last frame (`gait::walk`), for settling from.
    pub legs: Vec<(f32, f32)>,
    /// How far a snake's stride takes it (`Body::wave`), whatever its pace.
    pub wave: Option<f32>,
    /// Seconds it has kept still.
    still_for: f32,
    /// How high it flies now, eased, in the model's millimetres (`flight`).
    pub aloft: f32,
    /// How much it is in deep water rather than on its feet (`afloat`, `swan`), and
    /// how far a swan's wings are raised: 0 to 1, eased.
    pub afloat: f32,
    pub raised: f32,
    /// How far it has lain down to sleep (`slumber`): 0 to 1.
    pub asleep: f32,
    /// What a wyrm is about (`wyrm`).
    pub wyrm: super::wyrm::State,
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
            sneak: 0.0,
            settle: Some(Settle::default()),
            legs: Vec::new(),
            wave: None,
            still_for: 0.0,
            aloft: 0.0,
            afloat: 0.0,
            raised: 0.0,
            asleep: 0.0,
            wyrm: Default::default(),
        }
    }

    /// Eases the crouch towards sneaking (`on`) or standing for the frame.
    pub fn sneak_towards(&mut self, on: bool, seconds: f32) {
        let to = if on { 1.0 } else { 0.0 };
        self.sneak = step_towards(self.sneak, to, seconds / SNEAK_SECONDS);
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
        // Up at once, so the first steps are as long as the walk's (tokens
        // jumping a cell at a time ease both ways); down eased.
        self.pace = match now > self.pace && !jumping {
            true => now,
            false => self.pace + (now - self.pace) * follow,
        };
        self.still_for = match now < STILL_PACE {
            true => self.still_for + seconds,
            false => 0.0,
        };
        let walking = self.pace > STILL_PACE && self.still_for < STOP_SECONDS;
        self.moving = step_towards(self.moving, f32::from(walking), seconds / EASE_SECONDS);
        let trotting = if self.pace > TROT_PACE { 1.0 } else { 0.0 };
        self.trot = step_towards(self.trot, trotting, seconds / EASE_SECONDS);
        match (&mut self.settle, walking) {
            (Some(settle), false) => settle.since += seconds,
            (None, false) => self.settle = Some(Settle::from(&self.legs)),
            (Some(settle), true) => {
                // From standing: both legs upright, one planted, one in the air.
                // A snake goes on from the bends it lies in.
                if settle.done() && self.wave.is_none() {
                    self.phase = stride_shape(self.pace).0 / 2.0;
                }
                self.settle = None;
            }
            (None, true) => {}
        }
        if self.settle.is_none() {
            let stride =
                (self.wave).unwrap_or_else(|| stride_length(reach, self.pace.max(STILL_PACE)));
            self.phase = (self.phase + travelled / stride).rem_euclid(1.0);
        }
    }

    /// Holds the stride at a phase and pace (leg lengths a second) for screenshots.
    pub fn freeze(&mut self, phase: f32, pace: f32) {
        self.phase = phase.rem_euclid(1.0);
        self.pace = pace;
        self.moving = 1.0;
        self.settle = None;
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
