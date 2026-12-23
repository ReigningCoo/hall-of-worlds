//! An arm below the shoulder: from inside the skin down the biceps to the elbow, the
//! forearm's muscles thinning to a flat wrist, and on through the palm (`hand.rs`). Shares are of how
//! thick the arm is there as sleeves are made to fit it (`armour::arms`' `Arm::skin`),
//! so never over 1.

use bevy::prelude::*;
use shared::body::{Layout, Limb};

use super::super::{Shaped, point};
use super::build::Build;
use super::cut::Edge;
use super::hand::BareHand;
use super::oval::{Oval, loft};
use super::thick;

/// Goes on from the skin where it is cut for it.
pub(super) fn build(
    body: &mut Shaped,
    edge: Vec<Edge>,
    layout: &Layout,
    arm: &Limb,
    hand: Option<&BareHand>,
) {
    let mut ovals = ovals(layout, arm);
    let closed = hand.is_some();
    if let (Some(hand), Some(wrist)) = (hand, ovals.last_mut()) {
        let palm = hand.palm();
        wrist.along = (wrist.along + palm[0].along).normalize_or(wrist.along);
        ovals.extend(palm);
    }
    loft(body, edge, &ovals, Vec::new(), closed);
}

fn ovals(layout: &Layout, arm: &Limb) -> Vec<Oval> {
    let joints: Vec<Vec3> = layout.joints(arm).into_iter().map(point).collect();
    let (shoulder, elbow, wrist) = (joints[0], joints[1], joints[2]);
    let ((upper, _), (fore, _)) = (thick(arm, 0), thick(arm, 1));
    let above = (elbow - shoulder).normalize_or(Vec3::NEG_Y);
    let below = (wrist - elbow).normalize_or(Vec3::NEG_Y);
    let bend = (above + below).normalize_or(Vec3::NEG_Y);
    let build = Build::of(layout);
    // Outer and inner side, front, back.
    let up = |share: f32, shares: [f32; 4]| {
        let radius = upper + (fore * 1.05 - upper) * share;
        let radius = radius * build.arm(share);
        Oval::new(shoulder.lerp(elbow, share), above, radius, shares)
    };
    let down = |share: f32, shares: [f32; 4]| {
        let radius = fore * (1.05 - 0.35 * share) * build.arm(1.0 + share);
        Oval::new(elbow.lerp(wrist, share), below, radius, shares)
    };
    vec![
        up(0.76, [0.88, 0.88, 0.92, 0.93]),
        up(0.92, [0.92, 0.94, 0.84, 0.94]),
        Oval {
            along: bend,
            ..up(1.0, [0.95, 0.98, 0.84, 0.98])
        },
        down(0.1, [0.99, 0.95, 0.9, 0.95]),
        down(0.25, [0.99, 0.95, 0.97, 0.95]),
        down(0.45, [0.94, 0.9, 0.95, 0.9]),
        down(0.7, [0.82, 0.78, 0.9, 0.86]),
        down(0.9, [0.74, 0.7, 0.92, 0.9]),
        down(1.0, [0.72, 0.68, 0.95, 0.95]),
    ]
}
