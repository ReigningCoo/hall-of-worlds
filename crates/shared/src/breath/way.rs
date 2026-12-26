//! Where a breath leaves from and which way it goes, in three dimensions, so
//! one breathed from the air slopes down to whoever it is aimed at.

use crate::combat::Body;
use crate::facing::{Heading, UNIT};
use crate::spot::{Spot, root};

/// Where a breath leaves from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mouth {
    pub at: Spot,
    /// In units, as `combat::Body::height`: the ground's for a creature
    /// standing on it (its breath reaches the ground anyway), more by how high
    /// it flies for one in the air.
    pub height: i32,
}

impl Mouth {
    /// The mouth of `body` breathing towards `heading`: at its circle's edge
    /// that way. For one of several heads, `aside` is how far to the right of
    /// the middle it is, in units.
    pub fn of(body: &Body, heading: Heading, aside: i64) -> Self {
        let (dx, dy) = heading.unit();
        let ahead = body.size.radius();
        let at = body.at.offset(
            (dx * ahead - dy * aside) / UNIT,
            (dy * ahead + dx * aside) / UNIT,
        );
        Self {
            at,
            height: body.height,
        }
    }
}

/// A way in three dimensions, `UNIT` long.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Way {
    pub x: i64,
    pub y: i64,
    /// Up is positive.
    pub z: i64,
}

impl Way {
    /// Level, towards `heading`.
    pub fn level(heading: Heading) -> Self {
        let (x, y) = heading.unit();
        Self { x, y, z: 0 }
    }

    /// From `mouth` to where `body` stands; `None` when it is there already.
    pub fn towards(mouth: &Mouth, body: &Body) -> Option<Self> {
        let (x, y) = (body.at.x - mouth.at.x, body.at.y - mouth.at.y);
        let z = i64::from(body.height) - i64::from(mouth.height);
        let square = |n: i64| i128::from(n).pow(2);
        let length = root((square(x) + square(y) + square(z)) as u128) as i64;
        (length > 0).then(|| Self {
            x: x * UNIT / length,
            y: y * UNIT / length,
            z: z * UNIT / length,
        })
    }

    /// How much of it is along the ground, of `UNIT`.
    pub fn flat(self) -> i64 {
        root((self.x * self.x + self.y * self.y) as u128) as i64
    }
}

/// How a breath is aimed, fixed when its wind-up begins: neither the way nor
/// the heading follows anyone after that.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Aim {
    pub heading: Heading,
    pub way: Way,
}

impl Aim {
    /// `body` aiming at `target`; `None` when they stand on the same spot.
    pub fn at(body: &Body, target: &Body) -> Option<Self> {
        let heading = Heading::towards(body.at, target.at)?;
        let way = Way::towards(&Mouth::of(body, heading, 0), target);
        Some(Self {
            heading,
            way: way.unwrap_or(Way::level(heading)),
        })
    }
}
