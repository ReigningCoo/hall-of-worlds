//! Hooves: a wall sloping forwards from the coronet to the ground, lower at the heel,
//! with a sharp edge round a flat sole. A horse's is one round hoof; other hoofed
//! animals' are cloven, two claws with a gap between them and two small dewclaws behind.

use bevy::prelude::*;

use super::super::{Triangle, loft};
use super::Shank;

/// How a hoof stands on the ground.
struct Standing {
    middle: Vec3,
    /// Half as wide as the whole foot.
    wide: f32,
    /// How far in front of and behind the middle it reaches on the ground.
    toe: f32,
    heel: f32,
    /// How high the coronet is in front.
    high: f32,
}

/// Half of a round hoof's outline, across and from the heel to the toe: narrower and
/// flat across the heels.
const ROUND: [(f32, f32); 5] = [
    (0.45, 0.0),
    (0.88, 0.2),
    (1.0, 0.5),
    (0.8, 0.82),
    (0.3, 1.0),
];
/// A claw's: flat towards the gap, which opens to the toes.
const CLAW: [(f32, f32); 6] = [
    (0.05, 0.0),
    (0.8, 0.05),
    (1.0, 0.4),
    (0.76, 0.8),
    (0.3, 1.0),
    (0.12, 0.72),
];

impl Standing {
    fn of(shank: &Shank) -> Self {
        let [.., fetlock, ground] = shank.joints;
        let wide = (shank.thick[2] * 1.25).max(shank.foot * 0.24);
        // Slender legs' feet are given longer than their hooves are.
        let long = (shank.foot * 1.3).min(wide * 2.9);
        Standing {
            middle: Vec3::new(ground.x, 0.0, ground.z),
            wide,
            toe: long * 0.73,
            heel: long * 0.27,
            high: fetlock.y * 0.5,
        }
    }

    /// A point on the ground: across in half widths, and from the heel (0) to the toe (1).
    fn on_ground(&self, (across, forward): (f32, f32)) -> Vec3 {
        let z = (self.toe + self.heel) * forward - self.heel;
        self.middle + Vec3::new(across * self.wide, 0.0, z)
    }

    /// The same at the coronet: drawn in, further back at the toe, lower at the heel.
    fn at_coronet(&self, (across, forward): (f32, f32)) -> Vec3 {
        let back = self.high * (0.1 + 0.62 * forward);
        let high = self.high * (0.62 + 0.38 * forward);
        self.on_ground((across * 0.85, forward)) + Vec3::new(0.0, high, -back)
    }

    /// The wall and sole round this outline.
    fn wall(&self, foot: &mut Vec<Triangle>, outline: &[(f32, f32)]) {
        let ground = outline.iter().map(|at| self.on_ground(*at)).collect();
        let coronet = outline.iter().map(|at| self.at_coronet(*at)).collect();
        loft(foot, &[coronet, ground]);
    }

    /// Where the pastern goes into it.
    fn end(&self) -> Vec3 {
        let (heel, toe) = (self.at_coronet((0.0, 0.0)), self.at_coronet((0.0, 1.0)));
        heel.lerp(toe, 0.5) - Vec3::Y * self.high * 0.12
    }
}

/// One round hoof; where the pastern ends in it.
pub(super) fn single(foot: &mut Vec<Triangle>, shank: &Shank) -> Vec3 {
    let hoof = Standing::of(shank);
    let other = ROUND.into_iter().rev().map(|(x, z)| (-x, z));
    let outline: Vec<_> = ROUND.into_iter().chain(other).collect();
    hoof.wall(foot, &outline);
    hoof.end()
}

/// Two claws and two dewclaws, growing this far behind the fetlock's middle (in its own
/// radius); where the pastern ends in them.
pub(super) fn cloven(foot: &mut Vec<Triangle>, shank: &Shank, behind: f32) -> Vec3 {
    let hoof = Standing::of(shank);
    for side in [1.0, -1.0] {
        hoof.wall(foot, &CLAW.map(|(x, z)| (x * side, z)));
        dewclaw(foot, shank, side, behind);
    }
    hoof.end()
}

/// A small claw behind the fetlock, off the ground.
fn dewclaw(foot: &mut Vec<Triangle>, shank: &Shank, side: f32, behind: f32) {
    let (fetlock, thick) = (shank.joints[2], shank.thick[2]);
    let root = fetlock + Vec3::new(side * 0.42, -0.1, -behind) * thick;
    let tip = root + Vec3::new(side * 0.12, -0.95, -0.45) * thick;
    let round = [(0.0, 0.42), (0.34, -0.2), (-0.34, -0.2)];
    let round = round.map(|(x, y)| root + Vec3::new(x, y, 0.0) * thick);
    for at in 0..3 {
        let (a, b) = (round[at], round[(at + 1) % 3]);
        let out = (a + b) / 2.0 - (root + tip) / 2.0;
        let forward = (b - a).cross(tip - a).dot(out) >= 0.0;
        foot.push(if forward { [a, b, tip] } else { [b, a, tip] });
    }
}
