//! A collar: a leather band round the lower neck, square to the way the neck goes and
//! where it has narrowed from the trunk, with a small pouch hanging at the throat.

use std::f32::consts::TAU;

use bevy::prelude::*;
use shared::body::Layout;

use super::super::neck_curve::NeckCurve;
use super::fit::Fit;
use super::strap::Round;
use super::{Hold, Parts, Stuff, satchel};

/// Where along the neck it may go, in shares of the way from the trunk to the head.
const PLACES: [f32; 8] = [0.12, 0.2, 0.28, 0.36, 0.44, 0.52, 0.6, 0.68];
/// How much longer than at the narrowest of them it may be: this for each time a neck's
/// length holds its radius, so a long neck wears it low and one that is hardly there at
/// its narrowest, and no more than this.
const LONGER: f32 = 0.06;
const LONGEST: f32 = 0.22;
/// The band's width, as a share of the neck's radius there.
const WIDE: f32 = 0.3;

/// Where the collar goes: the lowest place on the neck that is narrow enough, which on
/// a beast with hardly any neck is the narrowest before its shoulders.
pub(super) fn place(fit: &Fit, layout: &Layout) -> Round {
    // No neck at all, only a head on a trunk: round the trunk's end.
    if layout.head.shape.is_none() {
        return Round::trunk(fit, 0.94);
    }
    let curve = NeckCurve::of(layout);
    let up = curve.chin - curve.root;
    let rounds = PLACES.map(|share| {
        // A body with no neck to speak of: on along its trunk.
        let along = curve.along(share).normalize_or(fit.axes.along);
        let under = Vec3::X.cross(along).normalize_or(fit.axes.front);
        let round = Round {
            middle: curve.at(share),
            along,
            side: Vec3::X,
            under,
        };
        // As long as its lower edge is, which may be on the trunk still.
        let long = round.length(fit);
        let edge = round.middle - along * long / TAU * WIDE;
        let lower = Round {
            middle: edge,
            ..round
        };
        (round, long.max(lower.length(fit)))
    });
    let least = (rounds.iter()).fold(f32::MAX, |least, round| least.min(round.1));
    let slender = up.length() / (least / TAU).max(1.0);
    let narrow = least * (1.0 + (slender * LONGER).min(LONGEST));
    let lowest = rounds.iter().find(|round| round.1 <= narrow);
    lowest.expect("the narrowest is").0
}

pub(super) fn build(parts: &mut Parts, fit: Fit, layout: &Layout) {
    let round = place(&fit, layout);
    let thick = round.length(&fit) / TAU;
    // Over the mane, but where it would go without one.
    let fit = &fit.over_mane(layout);
    let band = parts.of(Stuff::Leather, Hold::Skin);
    let throat = round.strap(band, fit, [thick * WIDE, thick * 0.07], 2.0);
    // Straight down from there, before the breast where that is behind it.
    let half = Vec3::new(thick * 0.3, thick * 0.27, thick * 0.17);
    let mut top = throat - Vec3::Y * thick * 0.02;
    for _ in 0..40 {
        let behind = |down: f32| top - Vec3::Z * half.z - Vec3::Y * down;
        if [0.5, 2.0]
            .iter()
            .all(|down| fit.is_clear(behind(half.y * down)))
        {
            break;
        }
        top += Vec3::Z * thick * 0.04;
    }
    satchel(parts, Hold::Neck, top, Vec3::Z, half);
}
