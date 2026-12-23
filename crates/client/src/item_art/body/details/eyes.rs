//! Eyes: each a low dome on the skin with a glint, inside dark lids: dark all over on
//! grazers, whose great pupils are all one sees of them, with a coloured iris on hunters.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::super::{Shaped, Triangle};
use super::face::{Face, Kind, Spot};
use super::{DARK, on_both, outwards, shade};

const GLINT: [u8; 3] = [236, 236, 230];
const AMBER: [u8; 3] = [196, 138, 44];

/// Where an eye is and how big: its share of the way to the nose, how many degrees up
/// round the head, how far it is turned to the front, and its half length as a share of
/// the head's.
fn place(kind: Kind) -> (f32, f32, f32, f32) {
    match kind {
        Kind::Horse => (0.3, 34.0, 0.0, 0.05),
        Kind::Camel => (0.32, 36.0, 0.0, 0.05),
        Kind::Cow => (0.36, 30.0, 0.1, 0.048),
        Kind::Cloven => (0.36, 32.0, 0.1, 0.055),
        Kind::Pig => (0.42, 42.0, 0.2, 0.035),
        Kind::Rabbit => (0.42, 24.0, 0.0, 0.1),
        Kind::Bear => (0.48, 52.0, 0.7, 0.038),
        Kind::Hunter => (0.48, 52.0, 0.7, 0.058),
        Kind::Cat => (0.46, 55.0, 0.45, 0.062),
        Kind::Bat => (0.47, 48.0, 0.4, 0.075),
        Kind::Reptile => (0.4, 40.0, 0.1, 0.062),
        Kind::Bird => (0.42, 14.0, 0.35, 0.19),
    }
}

/// How far a hunter's eyes look ahead rather than out of the side of its face, as a
/// share of the way they would; a grazer's watch both sides.
fn ahead(kind: Kind) -> f32 {
    match kind {
        Kind::Bear => 0.7,
        Kind::Hunter => 0.8,
        Kind::Cat | Kind::Bat => 1.0,
        Kind::Reptile => 0.3,
        Kind::Bird => 0.5,
        _ => 0.0,
    }
}

/// What an eye is like.
pub(in crate::item_art::body) struct Look {
    /// As `place` gives it.
    pub(in crate::item_art::body) place: (f32, f32, f32, f32),
    /// As `ahead` gives it.
    pub(in crate::item_art::body) ahead: f32,
    pub(in crate::item_art::body) lids: [u8; 3],
    /// None dark all over.
    pub(in crate::item_art::body) iris: Option<[u8; 3]>,
}

/// Where such an eye is on this face, and the way it looks.
pub(in crate::item_art::body) fn spot(face: &Face, look: &Look) -> Spot {
    let (share, turn, front, _) = look.place;
    let (up, across) = turn.to_radians().sin_cos();
    let mut spot = face.on(face.inside(share), face.way(across, up, front));
    let ahead = face.way(0.0, 0.0, 1.0) * look.ahead;
    spot.out = (spot.out + ahead).normalize_or(spot.out);
    spot
}

pub(super) fn build(details: &mut Shaped, face: &Face, coat: [u8; 3]) {
    let coloured = matches!(
        face.kind,
        Kind::Hunter | Kind::Cat | Kind::Reptile | Kind::Bird
    );
    let look = Look {
        place: place(face.kind),
        ahead: ahead(face.kind),
        lids: shade(coat, 0.35),
        iris: coloured.then_some(AMBER),
    };
    build_as(details, face, &look, 0.0);
}

/// Both eyes, this far off the skin.
pub(in crate::item_art::body) fn build_as(
    details: &mut Shaped,
    face: &Face,
    look: &Look,
    off: f32,
) {
    let mut spot = spot(face, look);
    spot.at = spot.off(off);
    let eye = Eye::of(face, spot, look);
    let mut add = |part: Vec<Triangle>, colour| {
        details.add_smooth(on_both(part));
        details.paint(colour);
    };
    add(eye.dome(1.3, 0.1, 0.25, 6), look.lids);
    if let Some(iris) = look.iris {
        add(eye.dome(0.95, 0.25, 0.35, 6), iris);
        add(eye.dome(0.42, 0.5, 0.12, 5), DARK);
    } else {
        add(eye.dome(1.0, 0.25, 0.4, 6), DARK);
    }
    add(vec![eye.glint()], GLINT);
}

/// An eye's place, with directions along it (towards the nose) and up it.
struct Eye {
    spot: Spot,
    along: Vec3,
    up: Vec3,
    half: f32,
}

impl Eye {
    fn of(face: &Face, spot: Spot, look: &Look) -> Self {
        let (along, across) = spot.along(face.way(-look.ahead, 0.12, 1.0));
        Eye {
            spot,
            along,
            up: across * across.y.signum(),
            half: look.place.3 * face.long,
        }
    }

    /// A low dome this share of the eye's size, its rim this far off the skin and
    /// bulging this much more, in half lengths.
    fn dome(&self, size: f32, off: f32, bulge: f32, points: usize) -> Vec<Triangle> {
        let size = size * self.half;
        let top = self.spot.off((off + bulge) * self.half);
        let rim = |at: usize| {
            let (sin, cos) = (at as f32 / points as f32 * TAU).sin_cos();
            let on = self.along * cos * size + self.up * sin * size * 0.8;
            self.spot.off(off * self.half) + on
        };
        (0..points)
            .map(|at| outwards([rim(at), rim((at + 1) % points), top], self.spot.out))
            .collect()
    }

    fn glint(&self) -> Triangle {
        let middle = self.spot.off(self.half * 0.66);
        let at = |along: f32, up: f32| middle + (self.along * along + self.up * up) * self.half;
        outwards([at(0.0, 0.2), at(0.4, 0.2), at(0.2, 0.52)], self.spot.out)
    }
}
