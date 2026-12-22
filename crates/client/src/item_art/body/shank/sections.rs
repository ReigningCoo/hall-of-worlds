//! What a leg is like down its length: the point of the hock standing out behind it, a
//! knee wider than it is deep, a cannon flat at its sides, the fetlock's knuckle and a
//! pastern sloping into the foot. Shares are of how thick the body says it is at each
//! joint, with the measured legs' (`cargo xtask shapes`) as a guide.

use bevy::prelude::*;

use super::Shank;
use super::ring::Ring;

/// The start of a leg too slender for the skin's cubes to hold, as a rabbit's: from up
/// by the hip or shoulder, just inside the skin that may be missing there.
pub(super) fn core(shank: &Shank) -> [Ring; 2] {
    let along = (shank.joints[0] - shank.top).normalize_or(Vec3::NEG_Y);
    [0.4, 0.95].map(|share| {
        let round = shank.thick[0] * 0.95;
        Ring {
            at: shank.top.lerp(shank.joints[0], share),
            along,
            across: round,
            front: round,
            back: round,
            on_skin: 1.0,
            sunk: 0.25,
        }
    })
}

/// The rings of a leg from inside the skin to the fetlock, and into its foot if it goes
/// on to one at `end`.
pub(super) fn of(shank: &Shank, end: Option<Vec3>) -> Vec<Ring> {
    let [upper, joint, fetlock, _] = shank.joints;
    let [top, low, ankle] = shank.thick;
    let above = (joint - upper).normalize_or(Vec3::NEG_Y);
    let below = (fetlock - joint).normalize_or(Vec3::NEG_Y);
    let bend = (above + below).normalize_or(Vec3::NEG_Y);
    let ring = |at: Vec3, along: Vec3, thick: f32, [across, front, back]: [f32; 3]| Ring {
        at,
        along,
        across: across * thick,
        front: front * thick,
        back: back * thick,
        on_skin: 0.0,
        sunk: 0.0,
    };
    let on = |share: f32, on_skin: f32, sunk: f32| Ring {
        on_skin,
        sunk,
        ..ring(
            upper.lerp(joint, share),
            above,
            top.lerp(low, share) * 0.95,
            [1.0; 3],
        )
    };
    let cannon = |share: f32| joint.lerp(fetlock, share);
    // The bone between the joints is slimmer than either.
    let slim = low.min(ankle * 1.15);
    let mut rings = vec![on(0.3, 1.0, 0.2), on(0.48, 1.0, -0.02)];
    rings.extend(match shank.hind {
        true => [
            Ring {
                on_skin: 0.7,
                sunk: -0.05,
                ..ring(upper.lerp(joint, 0.76), above, low, [0.76, 0.95, 1.4])
            },
            // The point of the hock, a little above where the leg bends.
            ring(upper.lerp(joint, 0.95), bend, low, [0.8, 0.98, 1.75]),
            ring(cannon(0.14), below, low, [0.8, 0.94, 1.2]),
        ],
        false => [
            Ring {
                on_skin: 0.7,
                sunk: -0.04,
                ..ring(upper.lerp(joint, 0.8), above, low, [0.9, 1.0, 1.05])
            },
            ring(upper.lerp(joint, 0.98), bend, low, [1.1, 1.12, 1.05]),
            ring(cannon(0.15), below, low, [0.95, 0.9, 1.08]),
        ],
    });
    rings.extend([
        ring(cannon(0.36), below, slim, [0.68, 0.82, 0.94]),
        ring(cannon(0.76), below, slim, [0.67, 0.8, 0.94]),
    ]);
    let Some(end) = end else {
        rings.push(ring(fetlock, below, ankle, [0.95, 0.95, 1.1]));
        return rings;
    };
    let pastern = (end - fetlock).normalize_or(Vec3::NEG_Y);
    let knuckle = (below + pastern).normalize_or(Vec3::NEG_Y);
    rings.extend([
        ring(fetlock, knuckle, ankle, [0.98, 0.96, 1.2]),
        ring(end, pastern, ankle, [0.84, 0.84, 0.84]),
    ]);
    rings
}
