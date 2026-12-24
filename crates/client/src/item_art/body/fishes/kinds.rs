//! What each of them is like beyond its measurements: its outline from the side and from
//! above, its fins and its face. To change a fish's look, change its row.

use shared::body::Layout;
use shared::creature::CreatureKind;

mod eel;
mod fish;
mod shark;

/// Rows of a body's outline.
const OUTLINE: usize = 12;

#[derive(Clone, Copy, Debug)]
pub(super) struct Kind {
    pub(super) is: Is,
    /// From the stalk of the tail to the nose: how far along, then its half width (in its
    /// widest) and how far its back and its belly are from its middle line (in its
    /// deepest half).
    outline: [[f32; 4]; OUTLINE],
    /// How finely its skin is cut, along it and round it.
    pub(super) ovals: usize,
    pub(super) corners: usize,
    pub(super) upright: &'static [Upright],
    pub(super) tail: &'static [[f32; 2]],
    pub(super) paired: &'static [Paired],
    /// How thick its fins are at their roots, in its deepest half; and how light, by
    /// turns from ray to ray and at their ends, beside its coat.
    pub(super) thick: f32,
    pub(super) light: [f32; 3],
    pub(super) face: FaceOf,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Is {
    Fish,
    Eel,
    Shark,
}

/// A fin along its back or under it: from its front, where along the body each ray
/// starts, how high it reaches and how far back it leans (in the body's deepest half).
#[derive(Clone, Copy, Debug)]
pub(super) struct Upright {
    pub(super) under: bool,
    pub(super) rays: &'static [[f32; 3]],
}

/// A left fin and the same on the right: where along and how far round the body (in turns
/// from its side) its front and its back leave it, and from the front how far back, out
/// and up each ray reaches.
#[derive(Clone, Copy, Debug)]
pub(super) struct Paired {
    pub(super) from: [f32; 2],
    pub(super) to: [f32; 2],
    pub(super) rays: &'static [[f32; 3]],
}

/// Places on its head: along it and round it, in turns from its side.
#[derive(Clone, Copy, Debug)]
pub(super) struct FaceOf {
    pub(super) eye: [f32; 2],
    /// Half its size, in the body's deepest half.
    pub(super) eye_half: f32,
    pub(super) iris: [u8; 3],
    /// From the corner of the mouth to its middle, at or under the nose.
    pub(super) mouth: &'static [[f32; 2]],
    /// How far along each gill slit is, and where it starts and ends round it; a bowed
    /// one is the edge of a gill cover.
    pub(super) gills: &'static [f32],
    pub(super) gill: [f32; 2],
    pub(super) bowed: f32,
    pub(super) nostril: [f32; 2],
}

impl Kind {
    pub(super) fn of(layout: &Layout) -> Self {
        match layout.parts.animal {
            Some(CreatureKind::Shark) => shark::SHARK,
            Some(CreatureKind::Eel) => eel::EEL,
            _ => fish::FISH,
        }
    }

    /// Its half width, back and belly this far along: a smooth curve through its rows,
    /// never past them.
    pub(super) fn outline_at(&self, along: f32) -> [f32; 3] {
        let rows = &self.outline;
        let next = (rows.iter())
            .position(|row| row[0] > along)
            .unwrap_or(OUTLINE - 1)
            .max(1);
        let (a, b) = (rows[next - 1], rows[next]);
        let long = b[0] - a[0];
        let t = ((along - a[0]) / long).clamp(0.0, 1.0);
        std::array::from_fn(|of| {
            let slope = |row: usize| {
                let to = |row: usize| {
                    (rows[row + 1][of + 1] - rows[row][of + 1]) / (rows[row + 1][0] - rows[row][0])
                };
                match row {
                    0 => to(0),
                    _ if row == OUTLINE - 1 => to(row - 1),
                    // Level where it turns, else gentler than either side (their
                    // harmonic mean).
                    _ => match (to(row - 1), to(row)) {
                        (p, q) if p * q <= 0.0 => 0.0,
                        (p, q) => 2.0 * p * q / (p + q),
                    },
                }
            };
            let (p, q) = (slope(next - 1) * long, slope(next) * long);
            let (t2, t3) = (t * t, t * t * t);
            a[of + 1] * (2.0 * t3 - 3.0 * t2 + 1.0)
                + p * (t3 - 2.0 * t2 + t)
                + b[of + 1] * (3.0 * t2 - 2.0 * t3)
                + q * (t3 - t2)
        })
    }
}
