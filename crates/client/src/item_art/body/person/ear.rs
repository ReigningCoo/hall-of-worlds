//! A person's ears: a rim curling round a hollow, standing out from the side of the
//! head behind the jaw, round, or drawn up and out to a point.

use bevy::prelude::*;
use shared::body::Layout;

use super::super::Triangle;
use super::head;
use crate::item_art::face_shape::FaceShape;

/// Round its edge from where it leaves the head in front, over the top and down to the
/// lobe: how far back and how far up, in shares of its height, and how much of the way
/// to a pointed ear's tip.
const EDGE: [[f32; 3]; 9] = [
    [0.0, 0.26, 0.0],
    [0.08, 0.44, 0.1],
    [0.26, 0.52, 0.42],
    [0.44, 0.42, 1.0],
    [0.52, 0.18, 0.34],
    [0.46, -0.1, 0.06],
    [0.32, -0.32, 0.0],
    [0.15, -0.45, 0.0],
    [0.0, -0.34, 0.0],
];
/// The middle of the hollow.
const HOLLOW: Vec2 = Vec2::new(0.22, 0.0);
/// How far from the hollow's middle to the edge its own edge and the rim's crest are.
const INNER: f32 = 0.62;
const CREST: f32 = 0.88;

/// The left ear, in millimetres.
pub(in crate::item_art::body) struct Ear {
    edge: Vec<Vec3>,
    middle: Vec3,
    /// Out of its hollow, as long as the ear is high.
    out: Vec3,
}

impl Ear {
    pub(in crate::item_art::body) fn of(layout: &Layout) -> Option<Self> {
        head::shape(layout).map(|shape| Self::on(&shape, layout.parts.ears as f32))
    }

    /// On this head, its tip `reach` past a round ear's.
    fn on(shape: &FaceShape, reach: f32) -> Self {
        let ears = shape.features.ears;
        let high = shape.half.y * 0.58 * ears.size;
        let reach = reach * ears.reach;
        let root = shape.on(88.0, -8.0, -4.0);
        // The longer it is, the more it stands out to the side.
        let spread = (32.0 + reach * 0.35).min(75.0) + ears.out;
        let spread = spread.to_radians();
        let back = Vec3::new(spread.sin(), 0.0, -spread.cos());
        let up = Vec3::new(0.0, 1.0, -0.14).normalize();
        let tip = back * 0.75 + up * (0.8 - reach * 0.004).max(0.4) * ears.up;
        let at = |x: f32, y: f32| root + (back * x + up * y) * high;
        Ear {
            edge: (EDGE.iter())
                .map(|&[x, y, pull]| at(x, y) + tip * reach * pull)
                .collect(),
            middle: at(HOLLOW.x, HOLLOW.y),
            out: Vec3::new(back.z.abs(), 0.0, back.x) * high,
        }
    }

    /// The edge drawn in towards the hollow's middle and standing out by a share of the
    /// ear's height.
    fn ring(&self, share: f32, out: f32) -> Vec<Vec3> {
        (self.edge.iter())
            .map(|&at| self.middle.lerp(at, share) + self.out * out)
            .collect()
    }

    /// Its back and its rim, in the skin's colour.
    pub(super) fn skin(&self) -> Vec<Triangle> {
        let (edge, crest) = (self.ring(1.0, 0.0), self.ring(CREST, 0.07));
        let inner = self.ring(INNER, -0.02);
        // Sunk into the head behind it.
        let behind = self.middle - self.out * 0.16 - Vec3::X * 6.0;
        let mut faces = Vec::new();
        for at in 0..edge.len() - 1 {
            faces.push([edge[at], edge[at + 1], behind]);
            for (from, to) in [(&edge, &crest), (&crest, &inner)] {
                faces.push([from[at], to[at + 1], from[at + 1]]);
                faces.push([from[at], to[at], to[at + 1]]);
            }
        }
        faces
    }

    /// Its hollow, darker.
    pub(in crate::item_art::body) fn hollow(&self) -> Vec<Triangle> {
        let inner = self.ring(INNER, -0.02);
        let deep = self.middle - self.out * 0.05;
        (inner.windows(2))
            .map(|pair| [pair[1], pair[0], deep])
            .collect()
    }
}
