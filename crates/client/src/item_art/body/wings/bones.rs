//! The bones of a wing beside four legs, showing round under its skin: a stout arm out of
//! the shoulder, a forearm, four fingers thinning to their ends, and claws at the wrist.

use bevy::prelude::*;
use shared::body::Side;

use super::super::Shaped;
use super::super::birds::sheet::{Point, quad};
use super::super::shaped::WingShare;
use super::fold::Fold;
use super::membrane::mirrored;
use super::tint;
use crate::common::rig::WingBone;

/// Places along a bone, and how thick it is there in the wing's reach.
type Thick = &'static [(f32, f32)];
const ARM: Thick = &[
    (-0.3, 0.036),
    (0.0, 0.037),
    (0.3, 0.031),
    (0.75, 0.021),
    (1.03, 0.023),
];
const FOREARM: Thick = &[
    (-0.03, 0.022),
    (0.2, 0.0235),
    (0.6, 0.0165),
    (0.92, 0.0145),
    (1.02, 0.0165),
];
const FINGER: Thick = &[(0.0, 0.0115), (0.34, 0.0085), (0.7, 0.0062), (1.0, 0.0022)];
const CLAW: Thick = &[(0.0, 0.009), (0.5, 0.0068), (1.0, 0.0008)];
/// Where the claws end, from the wrist, in its reach: one up and one out.
const CLAWS: [Vec3; 2] = [Vec3::new(0.012, 0.05, 0.05), Vec3::new(0.042, 0.012, 0.05)];

const SIDES: usize = 6;

/// All of them, the arm, forearm and claws only if it has them (`arm`).
pub(super) fn build(wings: &mut Shaped, fold: &Fold, arm: bool, (hide, claw): ([u8; 3], [u8; 3])) {
    let mut rods = Vec::new();
    if arm {
        rods.extend([
            (WingBone::Arm, [fold.shoulder, fold.elbow], ARM, hide),
            (WingBone::Forearm, [fold.elbow, fold.wrist], FOREARM, hide),
        ]);
    }
    rods.extend(fold.fingers.iter().enumerate().map(|(nth, end)| {
        let bone = WingBone::Finger(nth as u8);
        (bone, [fold.wrist, *end], FINGER, hide)
    }));
    rods.extend(CLAWS.into_iter().filter(|_| arm).map(|end| {
        let ends = [fold.wrist, fold.wrist + end * fold.reach];
        (WingBone::Forearm, ends, CLAW, claw)
    }));
    for side in Side::BOTH {
        for (bone, ends, thick, colour) in &rods {
            let from = wings.colours.len();
            rod(wings, (fold, side), (*bone, *ends), thick);
            tint(wings, from, *colour);
        }
    }
}

fn rod(
    wings: &mut Shaped,
    (fold, side): (&Fold, Side),
    (bone, [from, to]): (WingBone, [Vec3; 2]),
    thick: Thick,
) {
    let way = (to - from).normalize_or(Vec3::Z);
    let out = way.any_orthonormal_vector();
    let across = way.cross(out);
    let share = Some(WingShare {
        side: Side::Left,
        pair: fold.pair,
        from: Some(bone),
        to: bone,
        share: 0.0,
    });
    let rings: Vec<[Point; SIDES]> = (thick.iter())
        .map(|&(along, wide)| {
            std::array::from_fn(|at| {
                let turn = at as f32 / SIDES as f32 * std::f32::consts::TAU;
                let out = out * turn.cos() + across * turn.sin();
                let at = from.lerp(to, along) + out * wide * fold.reach;
                mirrored(&Point { at, out, share }, side)
            })
        })
        .collect();
    for pair in rings.windows(2) {
        for at in 0..SIDES {
            let next = (at + 1) % SIDES;
            let corners = [pair[0][at], pair[0][next], pair[1][next], pair[1][at]];
            quad(wings, corners, 255);
        }
    }
}
