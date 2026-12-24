//! Markings (`shared::sheet::Marks`): the skin's triangles split into those in the
//! coat's colour and those in the markings', by where each is on the body: under the
//! trunk's middle for a pale belly, parts of a measured head for a face, and patches
//! from the markings' own number laid over the trunk, neck, head and tops of the legs;
//! a brindle's or tiger's wavy stripes (`stripes`) across the trunk, neck and legs; a
//! drake's hood (the head and the neck's top half), a cock's hackles (the neck but its
//! underside), a bison's dark front, a jackal's saddle and an aurochs bull's eel stripe (the top of the back), crossed over the withers for a
//! donkey's cross; a fawn's spots over the back and upper flanks, a wild
//! piglet's pale lines along the trunk, and a leopard's rosettes.
//! `split` and `smooth` cut the triangles; an animal's spots are `dots`.

use bevy::prelude::*;
use shared::body::{Feet, Layout, MAX_BONES, RINGS};
use shared::sheet::{Face, Marks};

use super::super::model::{BodyPart, Bones};
use super::neck_curve::NeckCurve;
use super::{birds, fishes, reptiles, skin, snakes, trunk};

mod belly;
mod dots;
mod on_head;
mod smooth;
mod split;
mod stripes;

use on_head::place_on_head;
pub(in crate::item_art) use split::split;

/// What telling where a point is takes.
struct Body<'a> {
    layout: &'a Layout,
    bones: Bones,
    neck: NeckCurve,
    /// The tops of an animal's legs, none for any other body.
    legs: Vec<Vec3>,
    /// Where places are on a sprawling reptile, a snake or a fish, none for any other body.
    reptile: Option<reptiles::marks::Places<'a>>,
    snake: Option<snakes::marks::Places<'a>>,
    fish: Option<fishes::marks::Places>,
    /// How far up the neck a hood begins.
    hood_from: f32,
    /// How big a patch is, in millimetres: a share of the trunk's length.
    patch: f32,
}

/// How much of the trunk's length a patch's noise repeats over.
const PATCH_SHARE: f32 = 0.3;
/// How much of the patched parts is marked, from 0 (all) to 1 (none).
const PATCH_LEVEL: f32 = 0.52;
/// Where a donkey's shoulder stripe crosses the back, as a share of the way from
/// the hips to the shoulders, and half its width.
const CROSS_AT: f32 = 0.8;
const CROSS_WIDTH: f32 = 0.035;
/// Where a bison's dark front begins halfway up, as a share of the way from the hips to
/// the shoulders.
const CAPE_FROM: f32 = 0.86;
/// How much further back it begins at the belly than halfway up.
const CAPE_LEAN: f32 = 0.24;
/// A fawn's spots: their size as a share of a patch, and how much of the back
/// they cover, from 0 (all) to 1 (none).
const SPOT_SHARE: f32 = 0.14;
const SPOT_LEVEL: f32 = 0.74;
/// A piglet's lines: how many from the back to the belly, and how much of each
/// band is the line.
const LINES: f32 = 3.5;
const LINE_WIDTH: f32 = 0.32;
/// A leopard's rosettes: their size as a share of a patch, and the band of the
/// noise that is their ring (the middle, above it, stays the coat's).
const ROSETTE_SHARE: f32 = 0.2;
const ROSETTE_BAND: std::ops::Range<f32> = 0.6..0.7;

impl<'a> Body<'a> {
    fn of(layout: &'a Layout) -> Self {
        let rings = &layout.spine.rings;
        let length = (rings[rings.len() - 1].along - rings[0].along) as f32;
        let legs = match skin::is_animal(layout) {
            true => belly::leg_tops(layout),
            false => Vec::new(),
        };
        Body {
            layout,
            legs,
            reptile: (skin::is_reptile(layout)).then(|| reptiles::marks::Places::of(layout)),
            snake: snakes::is_snake(layout).then(|| snakes::marks::Places::of(layout)),
            fish: fishes::is_fish(layout).then(|| fishes::marks::Places::of(layout)),
            bones: Bones::of(layout),
            neck: NeckCurve::of(layout),
            // Bare from within the ruff.
            hood_from: match skin::is_bird(layout) && birds::Kind::of(layout).has_ruff() {
                true => 0.2,
                false => 0.5,
            },
            patch: (length * PATCH_SHARE).max(60.0),
        }
    }

    /// Whether a point of the skin is in the markings' colour.
    fn marked(&self, marks: &Marks, at: Vec3) -> bool {
        if let Some(snake) = &self.snake {
            return snake.marked(marks, at);
        }
        if let Some(fish) = &self.fish {
            return fish.marked(marks, at);
        }
        if let Some(reptile) = &self.reptile {
            let patched = marks
                .patches
                .is_some_and(|layout| self.patch_at(layout, at));
            return patched || reptile.marked(marks, at);
        }
        let part = self.bones.part_at(at);
        // No other marking is on a head.
        let heads = marks.belly || marks.hood || marks.face != Face::Bare;
        if part == BodyPart::HEAD && !heads && marks.patches.is_none() {
            return false;
        }
        let face = match part {
            BodyPart::HEAD => place_on_head(self.layout, at),
            _ => None,
        };
        // Ears and horns stand out of the head's outline, and stay the coat's.
        let on_head = face.filter(|place| place.inside);
        if part == BodyPart::HEAD && on_head.is_none() {
            // A bird's throat runs up under its beak.
            let bird = skin::is_bird(self.layout);
            return bird
                && (marks.hood || marks.belly && at.y < self.neck.chin.y && self.under_neck(at));
        }
        let belly = marks.belly
            && match part {
                BodyPart::NECK => self.under_neck(at),
                BodyPart::HEAD => on_head.is_some_and(|place| place.up < -0.25),
                _ => self.pale_under(part, at),
            };
        let face = on_head.is_some_and(|place| match marks.face {
            Face::Bare => false,
            Face::Mask => place.along > 0.2 && place.up < 0.3,
            Face::Blaze => place.along > 0.25 && place.up > 0.2 && place.across.abs() < 0.35,
            // An owl's is the discs round its eyes (`birds/eyes.rs`).
            Face::Whole => !skin::is_bird(self.layout),
        });
        let patched = marks
            .patches
            .is_some_and(|layout| self.patched(part) && self.patch_at(layout, at));
        let striped = marks.stripes && self.striped(part, at);
        // A drake's hood: the head and the neck's top half; a cock's hackles: the
        // neck but its underside.
        let hood = marks.hood
            && match part {
                BodyPart::HEAD => on_head.is_some(),
                BodyPart::NECK => self.up_neck(at) > self.hood_from,
                _ => false,
            };
        let hackles = marks.hackles
            && match part {
                BodyPart::NECK => self.layout.parts.hump_along > 0 || !self.under_neck(at),
                _ => self.caped(part, at),
            };
        let eel = marks.eel && part == BodyPart::TRUNK && self.down_back(at);
        let cross = marks.cross && part == BodyPart::TRUNK && self.over_shoulders(at);
        let spots = marks.spots && part == BodyPart::TRUNK && self.spotted(at);
        let lines = marks.lines && part == BodyPart::TRUNK && self.lined(at);
        let rosettes = marks.rosettes && part != BodyPart::HEAD && self.patched(part) && {
            ROSETTE_BAND.contains(&noise(at / (self.patch * ROSETTE_SHARE), 31))
        };
        belly
            || face
            || patched
            || striped
            || hood
            || hackles
            || eel
            || cross
            || spots
            || lines
            || rosettes
    }

    /// Whether a point is in a bison's dark front: from the top of the neck slanting down
    /// behind the elbows in a ragged edge, under the paler hump.
    fn caped(&self, part: u32, at: Vec3) -> bool {
        let shoulders = self.layout.spine.shoulders as f32;
        let ragged = noise(at / (self.patch * 0.4), 11) * 0.12;
        self.layout.parts.hump_along > 0
            && part != BodyPart::HEAD
            && trunk::along(self.layout, at) / shoulders
                > CAPE_FROM + ragged - trunk::underside(self.layout, at) * CAPE_LEAN
    }

    /// Whether a point is in a fawn's spots: small and round, over the back
    /// and the upper flanks.
    fn spotted(&self, at: Vec3) -> bool {
        trunk::underside(self.layout, at) < 0.1
            && noise(at / (self.patch * SPOT_SHARE), 23) > SPOT_LEVEL
    }

    /// Whether a point is in a piglet's lines: bands along the trunk from the
    /// hips to the shoulders, from the back down the flanks.
    fn lined(&self, at: Vec3) -> bool {
        let down = trunk::underside(self.layout, at);
        (-0.95..0.5).contains(&down) && ((down + 1.0) * LINES).rem_euclid(1.0) < LINE_WIDTH
    }

    /// Whether a point is in an eel stripe: the top of the back, or a jackal's ragged
    /// saddle down to the upper flanks.
    fn down_back(&self, at: Vec3) -> bool {
        let to = match self.layout.parts.feet {
            Feet::Digitigrade if self.is_animal() => {
                -0.62 + noise(at / (self.patch * 0.3), 13) * 0.5
            }
            _ => -0.9,
        };
        trunk::underside(self.layout, at) < to
    }

    /// Whether a point is in a donkey's shoulder stripe: a narrow band down
    /// each side over the withers, from the back to halfway down.
    fn over_shoulders(&self, at: Vec3) -> bool {
        let withers = self.layout.spine.shoulders as f32 * CROSS_AT;
        let wide = self.layout.spine.shoulders as f32 * CROSS_WIDTH;
        (trunk::along(self.layout, at) - withers).abs() < wide
            && trunk::underside(self.layout, at) < 0.0
    }

    /// How far up the neck a point is, from its root (0) to the head (1).
    fn up_neck(&self, at: Vec3) -> f32 {
        self.neck.share(at)
    }

    /// Whether it is an animal's body, in one smooth skin.
    fn is_animal(&self) -> bool {
        !self.legs.is_empty()
    }

    /// Whether a point is on the underside of the neck.
    fn under_neck(&self, at: Vec3) -> bool {
        let share = self.neck.share(at).clamp(0.0, 1.0);
        // Narrowing towards the breast, where a neck is far deeper.
        let last = &self.layout.spine.rings[RINGS - 1];
        let deep = (last.belly + last.back) as f32 / 2.0;
        let thin = self.layout.neck.radius as f32 * 0.3;
        let from = match self.is_animal() {
            true => (deep * 0.62).max(thin),
            false => thin,
        };
        (at - self.neck.at(share)).dot(self.neck.under(share))
            > thin + (from - thin) * (1.0 - share / 0.75).max(0.0)
    }

    /// Whether patches go on this part: the trunk, neck and head, and the top two bones
    /// of each limb.
    fn patched(&self, part: u32) -> bool {
        let part = part % BodyPart::UPPER;
        part <= BodyPart::HEAD || (part - 3) as usize % MAX_BONES < 2
    }

    /// Whether this point is in a patch of this layout.
    fn patch_at(&self, layout: u8, at: Vec3) -> bool {
        noise(at / self.patch, u32::from(layout)) > PATCH_LEVEL
    }
}

/// Smooth noise from 0 to 1, changing over about one unit, different for each seed.
pub(super) fn noise(at: Vec3, seed: u32) -> f32 {
    let base = at.floor();
    let t = at - base;
    let smooth = t * t * (Vec3::splat(3.0) - 2.0 * t);
    let corner = |x: i32, y: i32, z: i32| {
        hashed(
            [base.x as i32 + x, base.y as i32 + y, base.z as i32 + z],
            seed,
        )
    };
    let along_x = |y, z| corner(0, y, z) + (corner(1, y, z) - corner(0, y, z)) * smooth.x;
    let along_y = |z| along_x(0, z) + (along_x(1, z) - along_x(0, z)) * smooth.y;
    along_y(0) + (along_y(1) - along_y(0)) * smooth.z
}

/// A number from 0 to 1 for a corner of the noise's grid.
fn hashed([x, y, z]: [i32; 3], seed: u32) -> f32 {
    let mut h = seed.wrapping_mul(0x9e37_79b9)
        ^ (x as u32).wrapping_mul(0x85eb_ca6b)
        ^ (y as u32).wrapping_mul(0xc2b2_ae35)
        ^ (z as u32).wrapping_mul(0x27d4_eb2f);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a_2d39);
    h ^= h >> 15;
    (h & 0xffff) as f32 / 65535.0
}

#[cfg(test)]
mod tests;
