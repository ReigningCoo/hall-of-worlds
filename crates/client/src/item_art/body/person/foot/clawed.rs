//! Feet with claws: a lizard's, raised with the heel off the ground, on a broad pad
//! with four toes; and a bird's three toes forwards and one back. The claws themselves
//! are in a colour of their own (`horny.rs`).

use bevy::prelude::*;

use super::super::super::legs;
use super::super::tube::tube;
use super::{BareFoot, Shaped, Slice};

/// A toe with its claw: its joints with how thick it is, and the claw's end.
pub(super) struct Toe {
    pub(super) path: [(Vec3, f32); 3],
    pub(super) claw: Vec3,
}

impl BareFoot<'_> {
    /// On from the ball of a raised foot: the pad under it, to its toes' roots; narrow
    /// enough for a shoe in one.
    pub(super) fn raised(&self, shod: bool) -> Vec<Slice> {
        let ball = legs::ball_of(self.layout, self.leg);
        let (high, foot, radius) = (self.ankle.y, self.leg.foot as f32, self.radius);
        let squeezed = if shod { 0.8 } else { 1.0 };
        let slice = |top: [f32; 2], under: [f32; 2], half: f32| {
            let at = |[y, z]: [f32; 2]| Vec3::new(ball.x, high * y, ball.z + foot * z);
            Slice {
                top: at(top),
                under: at(under),
                half: radius * half * squeezed,
            }
        };
        vec![
            slice([0.68, 0.1], [0.06, -0.08], 1.02),
            slice([0.54, 0.2], [-0.06, 0.04], 1.25),
            slice([0.38, 0.32], [-0.06, 0.28], 1.32),
        ]
    }

    /// A raised foot's toes, spreading a little.
    fn raised_layout(&self) -> [Toe; 4] {
        let ball = legs::ball_of(self.layout, self.leg);
        let (foot, radius) = (self.leg.foot as f32, self.radius);
        let inside = -self.ankle.x.signum();
        [(0.95, 0.5), (0.34, 0.6), (-0.32, 0.58), (-0.95, 0.47)].map(|(across, reach)| {
            let thick = radius * 0.4;
            let at = |out: f32, forwards: f32, up: f32| {
                let x = ball.x + inside * across * radius * out;
                Vec3::new(x, thick * up, ball.z + foot * forwards)
            };
            let along = |share: f32| 0.24 + (reach - 0.24) * share;
            Toe {
                path: [
                    (at(0.9, along(0.0), 1.2), thick),
                    (at(1.12, along(0.55), 1.3), thick * 0.95),
                    (at(1.2, along(1.0), 0.85), thick * 0.72),
                ],
                claw: at(1.24, along(1.0) + 0.1, 0.05),
            }
        })
    }

    pub(super) fn raised_toes(&self, body: &mut Shaped) {
        for toe in self.raised_layout() {
            toe.flesh(body);
        }
    }

    /// A bird's toes, from the end of its shank.
    fn talon_layout(&self) -> [Toe; 4] {
        let (foot, radius, high) = (self.leg.foot as f32, self.radius, self.ankle.y);
        let inside = -self.ankle.x.signum();
        [(0.42, 0.52), (0.0, 0.62), (-0.42, 0.52), (0.0, -0.26)].map(|(across, forwards)| {
            let thick = radius * 0.42;
            let at = |share: f32, up: f32| {
                let x = self.ankle.x + inside * across * foot * 0.55 * share;
                Vec3::new(x, up, self.ankle.z + foot * forwards * share)
            };
            Toe {
                path: [
                    (at(0.02, high * 0.62), thick * 1.25),
                    (at(0.42, thick * 1.5), thick),
                    (at(0.9, thick * 0.75), thick * 0.7),
                ],
                claw: at(1.14, 0.5),
            }
        })
    }

    pub(super) fn talons(&self, body: &mut Shaped) {
        for toe in self.talon_layout() {
            toe.flesh(body);
        }
        let mut spurs = Vec::new();
        legs::spurs_of(&mut spurs, self.layout, self.leg);
        body.add_smooth(spurs);
    }

    /// Every toe that has a claw.
    pub(super) fn clawed(&self) -> Vec<Toe> {
        match self.layout.parts.feet {
            shared::body::Feet::Digitigrade => self.raised_layout().into(),
            shared::body::Feet::Talons => self.talon_layout().into(),
            _ => Vec::new(),
        }
    }
}

impl Toe {
    fn flesh(&self, body: &mut Shaped) {
        let (end, thick) = self.path[2];
        let way = (end - self.path[1].0).normalize_or(Vec3::Z);
        tube::<6>(body, &self.path, Vec3::X, end + way * thick * 0.5);
    }
}
