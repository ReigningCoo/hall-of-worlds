//! A dragon's horns: two long ones swept back from its skull (`Horns::Dragon`), and
//! short ones in a fan behind the jaw and over the eye.

use bevy::prelude::*;
use shared::body::{HeadShape, Layout};

use super::super::Shaped;
use super::super::details::horny::{self, Colours, spike};
use super::super::reptiles::Head;

/// A short horn on the left: its root and its tip (along the head, up and across), and
/// its thickness, all in the head's length.
type Short = ([f32; 3], [f32; 3], f32);
const SHORT: [Short; 4] = [
    // Behind the jaw, from the top down.
    ([0.14, 0.05, 0.13], [-0.14, 0.12, 0.27], 0.044),
    ([0.15, -0.03, 0.14], [-0.1, -0.02, 0.28], 0.04),
    ([0.18, -0.1, 0.11], [-0.02, -0.17, 0.21], 0.032),
    // Over the eye.
    ([0.36, 0.13, 0.115], [0.2, 0.225, 0.15], 0.034),
];

pub(super) fn build(details: &mut Shaped, layout: &Layout, shape: &HeadShape, horn: Colours) {
    horny::build_in(details, layout, shape, horn);
    let head = Head::of(layout, shape);
    for (root, tip, thick) in SHORT {
        for side in [1.0, -1.0] {
            let at =
                |[along, up, across]: [f32; 3]| -> Vec3 { head.at([along, up, across * side]) };
            spike(details, [at(root), at(tip)], thick * head.long, horn);
        }
    }
}
