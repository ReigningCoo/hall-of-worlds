//! What each snake is like beyond its measurements: its head's outline from above and
//! from the side, how narrow its neck is, and its eyes.

use shared::body::{HeadShape, Layout};
use shared::creature::CreatureKind;

use super::super::ovals::Oval;
use super::super::reptiles::Head;

const OUTLINE: usize = 9;

#[derive(Clone, Copy, Debug)]
pub(super) struct Kind {
    pub(super) is: Is,
    /// The head from its back to its nose: along it, half width, down and up, in its
    /// length.
    head: [[f32; 4]; OUTLINE],
    /// How thick the neck is, in what it is measured as.
    pub(super) neck: f32,
    /// How far along the head the eye is, and half its size.
    pub(super) eye: f32,
    pub(super) eye_half: f32,
    pub(super) iris: [u8; 3],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Is {
    Viper,
    Python,
}

/// Broad behind the jaws, a wedge from above, with a blunt nose.
const VIPER: Kind = Kind {
    is: Is::Viper,
    head: [
        [0.0, 0.24, 0.17, 0.2],
        [0.12, 0.38, 0.19, 0.24],
        [0.28, 0.47, 0.2, 0.27],
        [0.45, 0.44, 0.2, 0.28],
        [0.6, 0.35, 0.19, 0.26],
        [0.76, 0.27, 0.17, 0.22],
        [0.89, 0.22, 0.15, 0.18],
        [0.97, 0.15, 0.1, 0.13],
        [1.0, 0.06, 0.04, 0.06],
    ],
    neck: 0.84,
    eye: 0.62,
    eye_half: 0.075,
    iris: [206, 110, 34],
};

/// Longer, squarer at the nose, hardly wider than the neck.
const PYTHON: Kind = Kind {
    is: Is::Python,
    head: [
        [0.0, 0.25, 0.18, 0.19],
        [0.14, 0.31, 0.19, 0.22],
        [0.3, 0.35, 0.19, 0.24],
        [0.46, 0.32, 0.18, 0.23],
        [0.62, 0.26, 0.17, 0.2],
        [0.77, 0.21, 0.15, 0.17],
        [0.9, 0.18, 0.13, 0.14],
        [0.97, 0.13, 0.09, 0.1],
        [1.0, 0.05, 0.04, 0.04],
    ],
    neck: 0.8,
    eye: 0.66,
    eye_half: 0.052,
    iris: [190, 142, 62],
};

impl Kind {
    pub(super) fn of(layout: &Layout) -> Self {
        match layout.parts.animal {
            Some(CreatureKind::Viper) => VIPER,
            _ => PYTHON,
        }
    }
}

/// Its measured head, if it has one.
pub(super) fn head_shape(layout: &Layout) -> Option<HeadShape> {
    layout.head.shape.filter(|_| layout.head.length > 0)
}

/// Its places from the back of the head to the nose.
pub(super) fn outline(kind: &Kind) -> [[f32; 4]; OUTLINE] {
    kind.head
}

/// Across the head there.
pub(super) fn oval(kind: &Kind, head: &Head, along: f32) -> Oval {
    let next = (kind.head.iter())
        .position(|ring| ring[0] > along)
        .unwrap_or(OUTLINE - 1)
        .max(1);
    let (a, b) = (kind.head[next - 1], kind.head[next]);
    let t = ((along - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0);
    let [_, half, belly, back] = std::array::from_fn(|at| a[at] + (b[at] - a[at]) * t);
    Oval::new(
        head.at([along, (back - belly) / 2.0, 0.0]),
        head.way([1.0, 0.0, 0.0]),
        head.way([0.0, 1.0, 0.0]),
        half * head.long,
        (belly + back) / 2.0 * head.long,
    )
}
