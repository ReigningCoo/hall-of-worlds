//! An animal's spots: a leopard's all over, a lynx's, a hyena's or a fawn's on its back
//! and sides. Each stands round one corner of the skin and reaches part of the way to
//! the corners next to it, no two side by side, so they are small, round and evenly
//! spread whatever the skin's triangles are.

use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use shared::body::Feet;
use shared::sheet::Marks;

use super::super::Shaped;
use super::smooth::{Key, key};
use super::{Body, BodyPart, hashed, trunk};

/// How far a spot reaches, as a share of the way to the next corners on average, from
/// the smallest to the largest.
const REACH: (f32, f32) = (0.36, 0.54);
/// How far it may reach along any one side.
const MOST: f32 = 0.6;

/// The corners with a spot round them, and how far each reaches in millimetres.
#[derive(Default)]
pub(super) struct Dots(HashMap<Key, f32>);

impl Dots {
    /// The spots of these markings on this skin, none for others.
    pub(super) fn of(body: &Body, marks: &Marks, skin: &Shaped) -> Self {
        if !marks.spots && !marks.rosettes {
            return Self::default();
        }
        let mut numbers: HashMap<Key, usize> = HashMap::with_capacity(skin.triangles.len());
        let mut places: Vec<Vec3> = Vec::new();
        let mut number = |at: &Vec3| {
            *numbers.entry(key(*at)).or_insert_with(|| {
                places.push(*at);
                places.len() - 1
            })
        };
        // Every corner with one next to it, sorted: those next to one stand together.
        let mut sides: Vec<[usize; 2]> = Vec::with_capacity(skin.triangles.len() * 3);
        for triangle in &skin.triangles {
            let [a, b, c] = triangle.each_ref().map(&mut number);
            sides.extend([[a, b], [b, c], [c, a]]);
        }
        sides.sort_unstable();
        // In an order of their own, so they stand in no lines.
        let mut corners: Vec<(u32, Key, &[[usize; 2]])> = (sides.chunk_by(|a, b| a[0] == b[0]))
            .filter(|around| body.may_dot(marks, places[around[0][0]]))
            .map(|around| (key(places[around[0][0]]), around))
            .map(|(at, around)| ((chance(at) * 65535.0) as u32, at, around))
            .collect();
        corners.sort_unstable();
        let mut dots = HashMap::new();
        let mut dotted = vec![false; places.len()];
        for (_, corner, around) in corners {
            if around.iter().any(|[_, near]| dotted[*near]) {
                continue;
            }
            let far = (around.iter())
                .map(|[at, near]| places[*near].distance(places[*at]))
                .sum::<f32>();
            let reach = REACH.0 + (REACH.1 - REACH.0) * chance([corner[1], corner[2], corner[0]]);
            dots.insert(corner, far / around.len() as f32 * reach);
            dotted[around[0][0]] = true;
        }
        Dots(dots)
    }

    pub(super) fn has(&self, corner: Key) -> bool {
        self.0.contains_key(&corner)
    }

    /// Where a spot round one end of this side ends, as a share of the side.
    pub(super) fn edge(&self, from: Vec3, to: Vec3) -> Option<f32> {
        let long = from.distance(to).max(0.001);
        let share = |corner| self.0.get(&key(corner)).map(|far| (far / long).min(MOST));
        share(from).or_else(|| share(to).map(|share| 1.0 - share))
    }
}

/// A number from 0 to 1 of a corner's own.
fn chance(corner: Key) -> f32 {
    hashed(corner.map(|value| value as i32), 41)
}

impl Body<'_> {
    /// Whether a spot may stand here: a leopard's anywhere but its head and feet, any
    /// other's on the back and sides, and the tops of the legs of a hunter.
    fn may_dot(&self, marks: &Marks, at: Vec3) -> bool {
        let part = self.bones.part_at(at);
        if part == BodyPart::HEAD || !self.patched(part) {
            return false;
        }
        let hooved = self.layout.parts.feet == Feet::Hooves;
        let side = match part {
            BodyPart::TRUNK => trunk::underside(self.layout, at) < 0.45,
            BodyPart::NECK => false,
            _ => !hooved,
        };
        marks.rosettes || side
    }
}
