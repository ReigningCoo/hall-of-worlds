//! What each sprawling reptile is like beyond its measurements: its head's own outline,
//! how stout its neck and tail are, and what stands up from its head.

use shared::body::{HEAD_RINGS, HeadShape, Layout, Ring};
use shared::creature::CreatureKind;

/// A raised part of a head, on the left (in the middle, on both): its middle along from
/// the back of the skull, up and across, and its half sizes across, up and along, all in
/// the head's length.
#[derive(Clone, Copy, Debug)]
pub(in crate::item_art::body) struct Bump {
    pub(in crate::item_art::body) at: [f32; 3],
    pub(in crate::item_art::body) half: [f32; 3],
}

#[derive(Clone, Copy, Debug)]
pub(in crate::item_art::body) struct Kind {
    pub(in crate::item_art::body) is: Is,
    /// The head from the back of the skull to the nose: along it, half width, down and
    /// up, in thousandths of its length.
    head: [[i32; 4]; HEAD_RINGS],
    pub(in crate::item_art::body) bumps: &'static [Bump],
    /// How wide and how deep the neck is, in what it is measured as.
    pub(in crate::item_art::body) neck: [f32; 2],
    /// The tail along its length: half its width and height, in the trunk's.
    pub(super) tail: &'static [[f32; 3]],
    /// How many more cubes its skin is made of (`Blend::more`).
    pub(in crate::item_art::body) more: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::item_art::body) enum Is {
    Crocodile,
    /// A drake, a wyvern, a wyrm, and whatever other dragon has no head of its own yet.
    Dragon,
    Lizard,
    Tortoise,
}

/// A broad skull and a long flat snout, its sides coming in and swelling again at the
/// nostrils.
const CROCODILE: Kind = Kind {
    is: Is::Crocodile,
    head: [
        [0, 90, 50, 80],
        [130, 215, 95, 125],
        [270, 222, 100, 130],
        [410, 182, 88, 95],
        [560, 148, 76, 68],
        [740, 124, 66, 54],
        [910, 124, 56, 60],
        [1000, 80, 38, 40],
    ],
    bumps: &[
        Bump {
            at: [0.31, 0.12, 0.105],
            half: [0.05, 0.05, 0.07],
        },
        Bump {
            at: [0.93, 0.05, 0.035],
            half: [0.045, 0.034, 0.045],
        },
    ],
    neck: [0.88, 0.62],
    tail: &[
        [0.0, 0.66, 0.74],
        [0.15, 0.46, 0.58],
        [0.35, 0.27, 0.42],
        [0.6, 0.14, 0.28],
        [0.85, 0.06, 0.15],
        [1.0, 0.015, 0.03],
    ],
    more: 0.3,
};

/// A long narrow wedge, high at the brow.
const LIZARD: Kind = Kind {
    is: Is::Lizard,
    head: [
        [0, 70, 50, 60],
        [130, 158, 95, 118],
        [280, 172, 105, 140],
        [430, 152, 98, 134],
        [600, 116, 78, 98],
        [780, 90, 62, 76],
        [920, 80, 58, 68],
        [1000, 60, 50, 54],
    ],
    bumps: &[Bump {
        at: [0.4, 0.1, 0.105],
        half: [0.045, 0.042, 0.085],
    }],
    neck: [0.66, 0.6],
    tail: &[
        [0.0, 0.66, 0.74],
        [0.12, 0.47, 0.56],
        [0.3, 0.3, 0.4],
        [0.55, 0.17, 0.25],
        [0.8, 0.085, 0.13],
        [1.0, 0.015, 0.02],
    ],
    more: 0.3,
};

/// Deep in the jaw and heavy over the eyes, its snout squared off, its nostrils raised.
const DRAGON: Kind = Kind {
    is: Is::Dragon,
    head: [
        [0, 125, 110, 84],
        [130, 205, 160, 112],
        [290, 215, 165, 126],
        [430, 190, 172, 130],
        [600, 160, 156, 116],
        [780, 148, 146, 108],
        [920, 138, 128, 108],
        [1000, 88, 84, 70],
    ],
    bumps: &[
        // The brow over the eye.
        Bump {
            at: [0.41, 0.108, 0.125],
            half: [0.05, 0.04, 0.11],
        },
        // The jaw's muscle.
        Bump {
            at: [0.2, -0.05, 0.13],
            half: [0.06, 0.09, 0.12],
        },
        // The nostril.
        Bump {
            at: [0.92, 0.06, 0.045],
            half: [0.04, 0.034, 0.05],
        },
    ],
    neck: [0.9, 1.05],
    tail: &[
        [0.0, 0.58, 0.62],
        [0.12, 0.42, 0.47],
        [0.3, 0.28, 0.32],
        [0.55, 0.17, 0.19],
        [0.8, 0.085, 0.1],
        [1.0, 0.015, 0.02],
    ],
    more: 0.3,
};

/// A dragon's with no legs: its tail going on from its body, and more cubes for its length.
const WYRM: Kind = Kind {
    neck: [0.95, 1.05],
    tail: &[
        [0.0, 0.62, 0.62],
        [0.15, 0.54, 0.54],
        [0.35, 0.42, 0.42],
        [0.6, 0.27, 0.27],
        [0.82, 0.13, 0.14],
        [1.0, 0.02, 0.025],
    ],
    more: 1.0,
    ..DRAGON
};

/// Blunt and rounded, its jaws a beak.
const TORTOISE: Kind = Kind {
    is: Is::Tortoise,
    head: [
        [0, 110, 90, 90],
        [130, 205, 150, 175],
        [300, 238, 165, 215],
        [470, 236, 165, 222],
        [640, 205, 158, 200],
        [800, 160, 140, 160],
        [930, 108, 112, 112],
        [1000, 56, 74, 58],
    ],
    bumps: &[],
    neck: [0.8, 0.75],
    tail: &[[0.0, 0.2, 0.22], [0.5, 0.12, 0.14], [1.0, 0.02, 0.03]],
    more: 0.0,
};

impl Kind {
    /// While one creature changes into another, whichever its parts say.
    pub(in crate::item_art::body) fn of(layout: &Layout) -> Self {
        match layout.parts.animal {
            Some(CreatureKind::Crocodile) => CROCODILE,
            Some(CreatureKind::Tortoise) => TORTOISE,
            Some(CreatureKind::Dragon | CreatureKind::Drake | CreatureKind::Wyvern) => DRAGON,
            Some(CreatureKind::Wyrm) => WYRM,
            _ => LIZARD,
        }
    }
}

/// A reptile's head in its own outline, as long as it is measured.
pub(in crate::item_art::body) fn head_shape(layout: &Layout) -> Option<HeadShape> {
    let shape = layout.head.shape.filter(|_| layout.head.length > 0)?;
    let from = shape.rings[0].along;
    let long = (shape.rings[HEAD_RINGS - 1].along - from).max(1);
    let share = |thousandths: i32| thousandths * long / 1000;
    let rings = Kind::of(layout)
        .head
        .map(|[along, half, belly, back]| Ring {
            along: from + share(along),
            half: share(half),
            belly: share(belly),
            back: share(back),
        });
    Some(HeadShape { rings, ..shape })
}
