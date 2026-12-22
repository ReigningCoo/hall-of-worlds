//! Paws, and camels' and llamas' feet: a low pad on the ground with toes fanned out in
//! front of it, four on most, five on a bear's flat foot, two broad ones on a camel's.

use std::f32::consts::TAU;

use bevy::prelude::*;
use shared::body::Feet;

use super::super::{Triangle, loft};
use super::Shank;

/// A foot's shape on the ground.
struct Spread {
    middle: Vec3,
    /// Half as wide as the whole foot, and how high its toes are.
    wide: f32,
    high: f32,
    /// How far in front of and behind the middle it reaches.
    front: f32,
    back: f32,
}

impl Spread {
    /// The pad under the ankle and `COUNT` toes in front of it, each this share of the
    /// foot long, the middle ones furthest forwards; where the leg ends in it.
    fn draw<const COUNT: usize>(&self, foot: &mut Vec<Triangle>, toe_share: f32) -> Vec3 {
        let long = self.front + self.back;
        let toe = long * toe_share;
        let pad = (long - toe * 0.8) / 2.0;
        let pad_at = self.middle + Vec3::new(0.0, self.high * 0.62, pad - self.back);
        let half = Vec3::new(self.wide * 0.86, self.high * 0.62, pad);
        ball(foot, pad_at, half, 8);
        for at in 0..COUNT {
            // From -1 to 1 across the foot.
            let out = 2.0 * at as f32 / (COUNT - 1).max(1) as f32 - 1.0;
            let wide = self.wide / COUNT as f32 * 1.08;
            let reach = self.front - toe / 2.0 - out * out * toe * 0.42;
            let place = Vec3::new(out * (self.wide - wide), self.high * 0.46, reach);
            let half = Vec3::new(wide, self.high * 0.46, toe / 2.0);
            ball(foot, self.middle + place, half, 6);
        }
        self.middle + Vec3::new(0.0, self.high * 0.75, 0.0)
    }
}

/// A dog's or cat's paw, a bear's flat foot, or a rabbit's that `hops`.
pub(super) fn toes(foot: &mut Vec<Triangle>, shank: &Shank, feet: Feet, hops: bool) -> Vec3 {
    let [.., ankle, ground] = shank.joints;
    let (long, thick) = (shank.foot, shank.thick[2]);
    // A hopper's hind foot is long and its forepaw small.
    let long = long
        * if !hops {
            1.0
        } else if shank.hind {
            1.45
        } else {
            0.62
        };
    let spread = Spread {
        middle: Vec3::new(ground.x, 0.0, ground.z),
        wide: (thick * 1.3).max(long * 0.23),
        high: (thick * 1.15).max(long * 0.17).min(ankle.y * 0.8),
        front: long * 0.72,
        back: long * 0.28,
    };
    match feet {
        Feet::Plantigrade => spread.draw::<5>(foot, 0.3),
        _ => spread.draw::<4>(foot, 0.42),
    }
}

/// A camel's or llama's broad, soft foot, its two toes parted in front.
pub(super) fn pads(foot: &mut Vec<Triangle>, shank: &Shank) -> Vec3 {
    let [.., ankle, ground] = shank.joints;
    let long = shank.foot;
    let spread = Spread {
        middle: Vec3::new(ground.x, 0.0, ground.z),
        wide: (long * 0.36).max(shank.thick[2] * 1.3),
        high: ankle.y * 0.42,
        front: long * 0.68,
        back: long * 0.32,
    };
    spread.draw::<2>(foot, 0.5)
}

/// A ball stretched to these half sizes, with this many points round it, flat under it
/// and on top.
fn ball(foot: &mut Vec<Triangle>, middle: Vec3, half: Vec3, round: usize) {
    let ring = |out: f32, up: f32| -> Vec<Vec3> {
        (0..round)
            .map(|at| {
                let (sin, cos) = ((at as f32 + 0.5) / round as f32 * TAU).sin_cos();
                middle + half * Vec3::new(cos * out, up, sin * out)
            })
            .collect()
    };
    loft(foot, &[ring(0.55, 1.0), ring(1.0, 0.1), ring(0.8, -1.0)]);
}
