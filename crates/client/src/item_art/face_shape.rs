//! The shape of a person's head, by direction from its middle: a skull inside the
//! rounded one everything worn on a head is made to fit, and in front of it a brow, eye
//! sockets, a nose, cheeks, lips and a chin, from a real head's measurements
//! (`shared::body::PERSON_FACE`). The skin (`body/person/head.rs`) is drawn at its
//! corners, and what is on a face is laid on it (`body/details/person`); cloth, armour
//! and beards leave room for how far its chin stands out (`front`).

use bevy::prelude::*;
use shared::body::{FACE_LOWEST, FACE_RISES, FACE_TURNS, Layout, PERSON_FACE};

mod features;

pub(in crate::item_art) use features::Features;

/// Rows from near the crown down to under the chin, and columns from the middle of the
/// face round the left side to the middle of the back.
pub(in crate::item_art) const ROWS: usize = FACE_RISES.len();
pub(in crate::item_art) const COLUMNS: usize = FACE_TURNS.len();

/// How much further back the chin is than a real one, as a share of the head's depth:
/// what is worn on heads was made for one with no chin at all.
const CHIN_BACK: f32 = 0.12;

/// How much of a real nose's reach past the skull is kept, so helmets close over it.
const NOSE: f32 = 0.6;

/// How far in front of a head's middle there is room behind any closed helmet, as a
/// share of its half depth.
const MASKED: f32 = 1.04;

/// Where cloth over a mouth and nose starts, in half heads up from the head's middle.
const CLOTH_TOP: f32 = -0.12;

/// What covers a face, so that much of it is out of sight.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(in crate::item_art) enum FaceCover {
    #[default]
    None,
    /// Cloth over the mouth and nose: a bandana, a litham, half a mask.
    Cloth,
    /// A closed helmet or a whole mask.
    Helmet,
}

#[derive(Clone, Copy, Debug)]
pub(in crate::item_art) struct FaceShape {
    /// The middle of the head, and half its width, height and depth.
    pub(in crate::item_art) middle: Vec3,
    pub(in crate::item_art) half: Vec3,
    /// What its people and sex have that a plain head has not.
    pub(in crate::item_art) features: Features,
    /// Each corner in shares of the half sizes.
    corners: [[Vec3; COLUMNS]; ROWS],
}

impl FaceShape {
    /// The face of this body's people and sex, on a head this big.
    pub(in crate::item_art) fn new(layout: &Layout, middle: Vec3, half: Vec3) -> Self {
        let features = Features::of(layout.parts.people, layout.parts.sex);
        let corner = |row, column| {
            let place = (FACE_TURNS[column] as f32, rise(row, column));
            features.shape(place, settled(row, column))
        };
        FaceShape {
            middle,
            half,
            corners: std::array::from_fn(|row| std::array::from_fn(|at| corner(row, at))),
            features,
        }
    }

    /// The same behind what covers it: a nose, brow or jaw as far out as a helmet's face
    /// pressed flat, as it is out of sight; behind cloth only from under the eyes down.
    pub(in crate::item_art) fn behind(mut self, cover: FaceCover) -> Self {
        for corner in self.corners.as_flattened_mut() {
            let room = match cover {
                FaceCover::None => continue,
                FaceCover::Helmet => MASKED,
                FaceCover::Cloth => MASKED + smooth(CLOTH_TOP, CLOTH_TOP + 0.2, corner.y),
            };
            corner.z = corner.z.min(room);
        }
        self
    }

    /// A corner of the skin.
    pub(in crate::item_art) fn corner(&self, row: usize, column: usize) -> Vec3 {
        self.middle + self.corners[row][column] * self.half
    }
}

/// How far up a corner is, in degrees.
fn rise(row: usize, column: usize) -> f32 {
    let rise = FACE_RISES[row] as f32;
    match rise < 0.0 {
        true => rise * FACE_LOWEST[column] as f32 / -(FACE_RISES[ROWS - 1] as f32),
        false => rise,
    }
}

/// A corner in shares of the head's half sizes: the skull kept inside the rounded one,
/// and the lower face a little further back than it was measured.
fn settled(row: usize, column: usize) -> Vec3 {
    let (turn, rise) = (FACE_TURNS[column] as f32, rise(row, column));
    let far = PERSON_FACE[row][column] as f32 / 1000.0;
    // All of the skull but the face, from the brow down.
    let skull = smooth(1.0, 17.0, rise).max(smooth(50.0, 70.0, turn));
    let inside = far - 0.03 * (1.0 + ((far - 1.0) / 0.03).exp()).ln();
    let far = far + (inside - far) * skull;
    let (up, level) = rise.to_radians().sin_cos();
    let (across, ahead) = turn.to_radians().sin_cos();
    let mut at = Vec3::new(level * across, up, level * ahead) * far;
    at.z -= CHIN_BACK * smooth(-0.35, -1.0, at.y) * ahead.max(0.0);
    if at.z > 1.0 {
        at.z = 1.0 + (at.z - 1.0) * NOSE;
    }
    at
}

/// From 0 at `from` to 1 at `to`, easing in and out.
fn smooth(from: f32, to: f32, at: f32) -> f32 {
    let share = ((at - from) / (to - from)).clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

impl FaceShape {
    /// A point `off` the skin as it is drawn: this many degrees round from straight ahead
    /// (towards the left as it grows) and this far up, as the middle rows are.
    pub(in crate::item_art) fn on(&self, turn: f32, rise: f32, off: f32) -> Vec3 {
        let (turn, side) = (turn.abs(), turn.signum());
        let (column, u) = between(COLUMNS, turn, |at| FACE_TURNS[at] as f32);
        let (row, v) = between(ROWS, -rise, |at| -FACE_RISES[at] as f32);
        let [a, b] = [0, 1].map(|next| self.corner(row, column + next));
        let [c, d] = [0, 1].map(|next| self.corner(row + 1, column + next));
        // In whichever of the two triangles between its corners it is.
        let at = match v > u {
            true => a + (c - a) * v + (d - c) * u,
            false => a + (b - a) * u + (d - b) * v,
        };
        let out = (at - self.middle) / self.half * Vec3::new(1.0, 0.35, 1.0);
        let at = at + out.normalize_or(Vec3::Z) * off;
        Vec3::new(at.x * side, at.y, at.z)
    }

    /// Whether what covers a head down to this height at its sides goes over its ears.
    pub(in crate::item_art) fn ears_under(&self, edge: f32) -> bool {
        edge < self.middle.y + self.half.y * 0.1
    }
}

/// How far in front of the head's middle its face reaches at a height below that, as a
/// share of its half depth: `share` is 0 at the middle and -1 at the chin. For whatever
/// goes round a face, with the nose left out.
pub(in crate::item_art) fn front(share: f32) -> f32 {
    const FRONT: [(f32, f32); 7] = [
        (-1.02, 0.0),
        (-1.0, 0.72),
        (-0.93, 0.82),
        (-0.7, 0.96),
        (-0.4, 1.0),
        (-0.2, 1.0),
        (0.0, 0.98),
    ];
    let next = (FRONT.iter().position(|(at, _)| *at >= share)).unwrap_or(FRONT.len() - 1);
    let (from, to) = (FRONT[next.max(1) - 1], FRONT[next.max(1)]);
    let along = ((share - from.0) / (to.0 - from.0)).clamp(0.0, 1.0);
    from.1 + (to.1 - from.1) * along
}

/// Which of these steps (each more than the last) a value is after, and how far on from
/// it to the next it is.
fn between(steps: usize, value: f32, step: impl Fn(usize) -> f32) -> (usize, f32) {
    let next = (1..steps - 1).find(|&at| step(at) >= value);
    let next = next.unwrap_or(steps - 1);
    let (from, to) = (step(next - 1), step(next));
    (next - 1, ((value - from) / (to - from)).clamp(0.0, 1.0))
}
