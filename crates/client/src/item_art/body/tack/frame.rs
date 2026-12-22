//! A pack frame round a dromedary's hump: a wooden arch over the back before it and
//! behind it, each with two horns crossing on top, and rails along both sides.

use std::f32::consts::PI;

use bevy::prelude::*;

use super::fit::Fit;
use super::place::Place;
use super::shapes::bar;
use super::{Hold, Parts, Stuff};

/// The turns from the top of the back an arch goes through, on one side.
const ARCH: [f32; 4] = [0.0, 0.2 * PI, 0.36 * PI, 0.48 * PI];

pub(super) fn build(parts: &mut Parts, fit: &Fit, place: &Place, [from, to]: [f32; 2], over: f32) {
    let wood = parts.of(Stuff::Wood, Hold::Trunk);
    let up = -fit.axes.front;
    let half = fit.long * 0.013;
    let arch = |share: f32, turn: f32| {
        let trunk = fit.half(share);
        let way = Vec3::X * trunk.x * turn.sin() + up * trunk.y * turn.cos();
        fit.on(fit.middle(share), way.normalize(), over + half)
    };
    let ends = [(place.from + from) / 2.0, (place.to + to) / 2.0];
    // The rails clear the hump and the widest of the body between the arches.
    let low = ends.map(|share| arch(share, ARCH[2]));
    let height = (low[0].y + low[1].y) / 2.0;
    let beside = fit.beside([height - half, height + half], [low[0].z, low[1].z]);
    let rail = beside + over + half;
    for side in [-1.0, 1.0] {
        let over = |at: Vec3| Vec3::new(at.x * side, at.y, at.z);
        for share in ends {
            for pair in ARCH.windows(2) {
                let line = [arch(share, pair[0]), arch(share, pair[1])].map(over);
                bar(wood, line, fit.axes.along, Vec2::new(half * 1.4, half));
            }
            // A horn leaning over the middle, crossing the other side's.
            let trunk = fit.half(share);
            let foot = arch(share, 0.1 * PI);
            let tip = Vec3::new(-foot.x * 0.7, foot.y + trunk.y * 0.3, foot.z);
            let apart = Vec3::Z * half * side;
            bar(
                wood,
                [over(foot) + apart, over(tip) + apart],
                Vec3::Z,
                Vec2::splat(half),
            );
        }
        let past = fit.long * 0.03;
        let line = [
            Vec3::new(rail * side, height, low[0].z - past),
            Vec3::new(rail * side, height, low[1].z + past),
        ];
        bar(wood, line, Vec3::X, Vec2::splat(half));
    }
}
