//! A finger or thumb as a line from its knuckle through its joints to its tip.

use bevy::prelude::*;

#[derive(Clone, Debug, PartialEq)]
pub(in crate::item_art) struct Digit(pub(super) Vec<Vec3>);

impl Digit {
    pub(in crate::item_art) fn root(&self) -> Vec3 {
        self.0[0]
    }

    pub(in crate::item_art) fn length(&self) -> f32 {
        (self.0.windows(2))
            .map(|bone| bone[0].distance(bone[1]))
            .sum()
    }

    /// The point this far along it from the knuckle, and the way it goes there; past
    /// its tip, straight on.
    pub(in crate::item_art) fn at(&self, far: f32) -> (Vec3, Vec3) {
        let mut left = far;
        let last = self.0.len() - 2;
        for (at, bone) in self.0.windows(2).enumerate() {
            let long = bone[0].distance(bone[1]);
            if left <= long || at == last {
                let way = (bone[1] - bone[0]).normalize_or(Vec3::NEG_Y);
                return (bone[0] + way * left, way);
            }
            left -= long;
        }
        (self.0[0], Vec3::NEG_Y)
    }

    /// The line between two places this far along it, through any joints between, each
    /// point with how far along it is.
    pub(in crate::item_art) fn between(&self, from: f32, to: f32) -> Vec<(Vec3, f32)> {
        let mut points = vec![(self.at(from).0, from)];
        let mut along = 0.0;
        for bone in self.0.windows(2) {
            along += bone[0].distance(bone[1]);
            if along > from + 0.5 && along < to - 0.5 {
                points.push((bone[1], along));
            }
        }
        points.push((self.at(to).0, to));
        points
    }

    /// Only this share of it from the knuckle.
    pub(in crate::item_art) fn cut(&self, share: f32) -> Self {
        let line = self.between(0.0, self.length() * share);
        Self(line.into_iter().map(|(at, _)| at).collect())
    }
}
