//! Solids blended into one: where two meet, the skin rounds across the join instead of
//! creasing.

use bevy::prelude::*;

use super::outline::Outline;
use super::ringed::Ringed;
use super::solid::{Section, Tube, ball};
use super::torso::Torso;

/// One solid of a skin.
#[derive(Clone, Debug)]
pub(super) enum Solid {
    /// Tubes one after another, each beginning where the last ends: one limb or
    /// muscle, with nothing to round where they join.
    Chain(Vec<Tube>),
    Ringed(Ringed),
    Torso(Box<Torso>),
    /// An oval ball: its middle and half sizes.
    Ball(Vec3, Vec3),
}

impl Solid {
    fn outside(&self, point: Vec3) -> f32 {
        match self {
            Solid::Chain(tubes) => {
                (tubes.iter()).fold(f32::MAX, |nearest, tube| tube.outside(point, nearest))
            }
            Solid::Ringed(ringed) => ringed.outside(point),
            Solid::Torso(torso) => torso.outside(point),
            Solid::Ball(middle, half) => ball(point - *middle, *half),
        }
    }

    fn bounds(&self) -> [Vec3; 2] {
        match self {
            Solid::Chain(tubes) => {
                (tubes.iter()).fold([Vec3::MAX, Vec3::MIN], |[low, high], tube| {
                    let [from, to] = tube.bounds();
                    [low.min(from), high.max(to)]
                })
            }
            Solid::Ringed(ringed) => ringed.bounds(),
            Solid::Torso(torso) => torso.bounds(),
            Solid::Ball(middle, half) => [*middle - *half, *middle + *half],
        }
    }
}

impl Solid {
    /// Tubes through these sections in turn.
    pub(super) fn chain(sections: &[Section]) -> Self {
        let tubes = sections.windows(2);
        Solid::Chain(tubes.map(|pair| Tube::new(pair[0], pair[1])).collect())
    }
}

/// A solid with how softly it joins those before it and the box it matters in.
#[derive(Clone, Debug)]
struct Joined {
    solid: Solid,
    soft: f32,
    low: Vec3,
    high: Vec3,
}

/// How near its skin a blend is kept in its outline: further than any join stands out
/// of the solids it is between.
const NEAR: f32 = 30.0;
/// Over how much it is rounded off where it is held in.
const EASE: f32 = 10.0;

/// Every solid of a skin.
#[derive(Clone, Debug, Default)]
pub(super) struct Blend {
    solids: Vec<Joined>,
    /// The box in which it is drawn finer: its head.
    pub(super) fine: [Vec3; 2],
    /// How many more cubes it is made of than another, as a share (`grid.rs`).
    pub(super) more: f32,
    /// What it never stands out of, if anything.
    pub(super) outline: Option<Outline>,
}

impl Blend {
    /// Adds a solid, its join with the rest rounded over about `soft` millimetres.
    pub(super) fn add(&mut self, solid: Solid, soft: f32) {
        let soft = soft.max(1.0);
        let [low, high] = solid.bounds();
        self.solids.push(Joined {
            solid,
            soft,
            low: low - soft,
            high: high + soft,
        });
    }

    /// The same for a head, drawn finer than the rest.
    pub(super) fn add_fine(&mut self, solid: Solid, soft: f32) {
        self.fine = solid.bounds();
        self.add(solid, soft);
    }

    /// How far a point is outside the skin (negative inside), the same on both sides.
    pub(super) fn outside(&self, point: Vec3) -> f32 {
        let point = Vec3::new(point.x.abs(), point.y, point.z);
        let mut nearest = f32::MAX;
        for joined in &self.solids {
            // Outside its box, a solid is at least as far off as the box is.
            let to_box = (joined.low - point).max(point - joined.high);
            if to_box.max(Vec3::ZERO).length() > nearest.max(0.0) {
                continue;
            }
            let next = joined.solid.outside(point);
            let close = (joined.soft - (nearest - next).abs()).max(0.0) / joined.soft;
            nearest = nearest.min(next) - close * close * joined.soft * 0.25;
        }
        match &self.outline {
            // Its joins never reach further out of its solids than this.
            Some(outline) if nearest.abs() < NEAR => {
                let outside = outline.outside(point);
                let close = (EASE - (nearest - outside).abs()).max(0.0) / EASE;
                nearest.max(outside) + close * close * EASE * 0.25
            }
            _ => nearest,
        }
    }

    /// The box the skin is in, with room for its joins.
    pub(super) fn bounds(&self) -> [Vec3; 2] {
        (self.solids.iter()).fold([Vec3::MAX, Vec3::MIN], |[low, high], joined| {
            [low.min(joined.low), high.max(joined.high)]
        })
    }

    /// How far a point is outside the skin, and which way is out of it there, as long
    /// as that distance grows steeply: from four points about it, `step` off.
    pub(super) fn way_out(&self, point: Vec3, step: f32) -> (f32, Vec3) {
        const ABOUT: [Vec3; 4] = [
            Vec3::new(1.0, -1.0, -1.0),
            Vec3::new(-1.0, -1.0, 1.0),
            Vec3::new(-1.0, 1.0, -1.0),
            Vec3::new(1.0, 1.0, 1.0),
        ];
        let (mut sum, mut out) = (0.0, Vec3::ZERO);
        for way in ABOUT {
            let outside = self.outside(point + way * step);
            sum += outside;
            out += way * outside;
        }
        (sum / 4.0, out / (4.0 * step))
    }
}
