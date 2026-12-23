//! A leg below the hip: from inside the skin down the thigh to a narrow knee, a calf
//! standing out behind the shin, and a slim ankle, on into the foot (`foot.rs`). Shares are of how thick
//! the leg is there as hose are made to fit it (`armour::legs`' `Leg::skin`), so never
//! over 1.

use bevy::prelude::*;
use shared::body::{Feet, Layout, Limb};

use super::super::{Shaped, legs};
use super::build::Build;
use super::cut::Edge;
use super::foot::BareFoot;
use super::oval::{Oval, loft};
use super::thick;
use crate::item_art::hand::Ends;

/// Goes on from the skin where it is cut for it.
pub(super) fn build(body: &mut Shaped, edge: Vec<Edge>, layout: &Layout, leg: &Limb, ends: Ends) {
    let (standing, shod) = (ends.standing(layout), ends.hide_feet(layout));
    // In shoes a foot is as they are.
    let layout = if shod { &standing } else { layout };
    let foot = BareFoot::of(layout, leg, ends).rings(shod);
    let closed = !foot.is_empty();
    loft(body, edge, &ovals(layout, &standing, leg), foot, closed);
}

/// How far down the shin the calf is thickest, as clothes have it.
const CALF: f32 = 0.3;

/// Down to the foot this body has, its legs bent as they are `standing`.
fn ovals(layout: &Layout, standing: &Layout, leg: &Limb) -> Vec<Oval> {
    let [hip, knee, ankle] = legs::bend(standing, leg);
    let ((thigh, knee_thick), (calf, thin)) = (thick(leg, 0), thick(leg, 1));
    let above = (knee - hip).normalize_or(Vec3::NEG_Y);
    let below = (ankle - knee).normalize_or(Vec3::NEG_Y);
    let bend = (above + below).normalize_or(Vec3::NEG_Y);
    let build = Build::of(layout);
    // Outer and inner side, front, back.
    let up = |share: f32, shares: [f32; 4]| {
        let radius = (thigh + (knee_thick - thigh) * share) * build.leg(share);
        Oval::new(hip.lerp(knee, share), above, radius, shares)
    };
    let down = |share: f32, shares: [f32; 4]| {
        let radius = match share < CALF {
            true => knee_thick + (calf - knee_thick) * share / CALF,
            false => calf + (thin - calf) * (share - CALF) / (1.0 - CALF),
        };
        let radius = radius * build.leg(1.0 + share);
        Oval::new(knee.lerp(ankle, share), below, radius, shares)
    };
    let mut ovals = vec![
        up(0.6, [0.94, 0.91, 0.98, 0.94]),
        up(0.75, [0.92, 0.88, 0.98, 0.9]),
        up(0.87, [0.86, 0.88, 0.93, 0.85]),
        up(0.95, [0.86, 0.9, 0.95, 0.82]),
        Oval {
            along: bend,
            ..up(1.0, [0.86, 0.9, 0.96, 0.82])
        },
        down(0.07, [0.85, 0.88, 0.9, 0.85]),
        down(0.17, [0.9, 0.88, 0.85, 0.96]),
        down(CALF, [0.92, 0.9, 0.82, 0.99]),
        down(0.45, [0.9, 0.88, 0.8, 0.98]),
        down(0.65, [0.84, 0.82, 0.8, 0.9]),
        down(0.85, [0.84, 0.84, 0.84, 0.92]),
        down(1.0, [0.92, 0.95, 0.95, 0.99]),
    ];
    match layout.parts.feet {
        // On from the raised heel to the ball of the foot.
        Feet::Digitigrade => {
            let ball = legs::ball_of(layout, leg);
            let on = (ball - ankle).normalize_or(below);
            if let Some(heel) = ovals.last_mut() {
                heel.along = (below + on).normalize_or(below);
            }
            ovals.push(Oval::new(ankle.lerp(ball, 0.3), on, thin, [0.8; 4]));
        }
        Feet::Plantigrade | Feet::Hooves => {}
        // Into its toes, open inside them.
        _ => ovals.push(Oval::new(
            ankle + below * thin * 0.6,
            below,
            thin,
            [0.93; 4],
        )),
    }
    ovals
}
