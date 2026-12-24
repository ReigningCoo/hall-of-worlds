//! What is caught in it, a little way in: bones, bubbles and dark specks, by how far round
//! it and how far up.

use bevy::prelude::*;
use shared::body::Jelly;

use super::super::Shaped;
use super::{Mass, shade, through};

const BONE: [u8; 3] = [236, 228, 200];
const AIR: [u8; 3] = [255, 255, 255];

/// Two ends of a bone.
type Bone = [[f32; 2]; 2];

const IN_OOZE: ([Bone; 3], [[f32; 3]; 8]) = (
    [
        [[0.22, 0.52], [0.31, 0.62]],
        [[0.63, 0.36], [0.69, 0.5]],
        [[0.92, 0.62], [0.99, 0.52]],
    ],
    // Bubbles: where, and half their size.
    [
        [0.14, 0.7, 0.075],
        [0.18, 0.62, 0.04],
        [0.38, 0.4, 0.06],
        [0.46, 0.72, 0.07],
        [0.55, 0.55, 0.045],
        [0.78, 0.68, 0.075],
        [0.84, 0.36, 0.055],
        [0.05, 0.3, 0.06],
    ],
);

const IN_SLIME: ([Bone; 2], [[f32; 3]; 9]) = (
    [[[0.1, 0.62], [0.2, 0.74]], [[0.6, 0.6], [0.66, 0.78]]],
    [
        [0.3, 0.62, 0.07],
        [0.35, 0.74, 0.04],
        [0.44, 0.5, 0.05],
        [0.52, 0.8, 0.08],
        [0.75, 0.58, 0.065],
        [0.8, 0.72, 0.04],
        [0.92, 0.66, 0.075],
        [0.0, 0.52, 0.045],
        [0.05, 0.86, 0.05],
    ],
);

pub(super) fn build(details: &mut Shaped, mass: &Mass, jelly: [u8; 3]) {
    let (bones, bubbles): (&[Bone], &[[f32; 3]]) = match mass.is {
        Jelly::Puddle => (&IN_SLIME.0, &IN_SLIME.1),
        _ => (&IN_OOZE.0, &IN_OOZE.1),
    };
    let (on, size) = (mass.surface(), mass.half);
    let off = size * 0.012;
    for bone in bones {
        let [a, b] = bone.map(Vec2::from);
        let path = [0.0, 0.34, 0.67, 1.0].map(|t| a.lerp(b, t));
        details.add_smooth(on.strip(&path, |_| size * 0.034, off));
        for end in [a, b] {
            details.add_smooth(on.dome(end, size * 0.062, [off * 0.5, off * 1.6], 5));
        }
    }
    details.paint(through(jelly, BONE, 0.6));
    for &[round, up, half] in bubbles {
        let place = Vec2::new(round, up);
        // A dark edge, a light middle.
        details.add_smooth(on.dome(place, size * half * 1.25, [-off * 0.5, off * 1.5], 7));
        details.paint(shade(jelly, 0.7));
        details.add_smooth(on.dome(place, size * half, [off * 0.4, off * 2.6], 7));
        details.paint(through(jelly, AIR, 0.38));
    }
}
