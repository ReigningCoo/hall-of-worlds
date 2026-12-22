//! The solids a skin is blended from, each telling how far a point is outside it
//! (negative inside): right at the surface, and near enough close to it.

use bevy::prelude::*;

/// How far a point `from` an oval ball's middle is outside it, in the ball's own
/// directions, with these half sizes.
pub(super) fn ball(from: Vec3, half: Vec3) -> f32 {
    let near = (from / half).length();
    let steep = (from / (half * half)).length();
    if steep <= f32::EPSILON {
        return -half.min_element();
    }
    let outside = near * (near - 1.0) / steep;
    if outside <= 0.0 {
        return outside;
    }
    // Beside a flat ball's rim that is far too little, which would turn the skin in:
    // it is at least as far off as the box the ball is in.
    outside.max((from.abs() - half).max(Vec3::ZERO).length())
}

/// A place along a tube: its middle and its half width and half depth there.
#[derive(Clone, Copy, Debug)]
pub(super) struct Section {
    pub(super) at: Vec3,
    pub(super) half: Vec2,
}

impl Section {
    pub(super) fn new(at: Vec3, across: f32, deep: f32) -> Self {
        Section {
            at,
            half: Vec2::new(across.max(1.0), deep.max(1.0)),
        }
    }
}

/// An oval tube from one section to another, rounded at both ends: a muscle, or a
/// length of a leg or neck. Its width is across the body and its depth square to that.
#[derive(Clone, Copy, Debug)]
pub(super) struct Tube {
    from: Section,
    to: Section,
    along: Vec3,
    deep: Vec3,
    across: Vec3,
    long: f32,
    /// The most it reaches from its middle line.
    reach: f32,
    /// How round its ends are: 1 as balls, less the flatter.
    round: f32,
}

impl Tube {
    pub(super) fn new(from: Section, to: Section) -> Self {
        let way = to.at - from.at;
        let along = way.normalize_or(Vec3::NEG_Y);
        let deep = along.cross(Vec3::X).normalize_or(Vec3::Z);
        let half = from.half.max(to.half);
        Tube {
            from,
            to,
            along,
            deep,
            across: along.cross(deep),
            long: way.length().max(1.0),
            // To the corner of the box round its thickest place.
            reach: half.extend(half.min_element()).length(),
            round: 1.0,
        }
    }

    /// The same with nearly flat ends, reaching little further than its sections.
    pub(super) fn blunt(self) -> Self {
        Tube {
            round: 0.25,
            ..self
        }
    }

    /// How far a point is outside it, or `nearest` if that is less.
    pub(super) fn outside(&self, point: Vec3, nearest: f32) -> f32 {
        let from = point - self.from.at;
        let up = from.dot(self.along);
        let share = (up / self.long).clamp(0.0, 1.0);
        // Never nearer than its middle line is, less the most it reaches from that:
        // most tubes of a chain are told to be too far by this alone.
        let clear = nearest + self.reach;
        let middle = from - self.along * (share * self.long);
        if clear > 0.0 && middle.length_squared() > clear * clear {
            return nearest;
        }
        let half = self.from.half.lerp(self.to.half, share);
        let past = up - share * self.long;
        let local = Vec3::new(from.dot(self.across), from.dot(self.deep), past);
        ball(local, half.extend(half.min_element() * self.round)).min(nearest)
    }

    /// The box it is in.
    pub(super) fn bounds(&self) -> [Vec3; 2] {
        let reach = |section: &Section| Vec3::splat(section.half.max_element());
        let (from, to) = (reach(&self.from), reach(&self.to));
        [
            (self.from.at - from).min(self.to.at - to),
            (self.from.at + from).max(self.to.at + to),
        ]
    }
}
