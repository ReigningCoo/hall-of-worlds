//! A tail that grows out of a people's back (a kobold's, a lizardfolk's, a minotaur's):
//! on from where their skin is cut across its root (`skin/rump.rs`), a little deeper
//! than it is wide, thinning to its tip.

use bevy::prelude::*;
use shared::body::{Layout, Tail};

use super::super::tail::tail_path;
use super::super::{Shaped, skin};
use super::cut::Cut;
use super::oval::{Oval, loft};

/// How far along each length of the tail its ovals are.
const ALONG: [&[f32]; 3] = [&[0.75], &[0.0, 0.5], &[0.0, 0.5, 0.92]];

pub(super) fn build(body: &mut Shaped, layout: &Layout) {
    let Some(root) = skin::person_tail(layout) else {
        return;
    };
    let edge = Cut {
        at: root.cut,
        along: root.along,
        thick: root.thick,
    }
    .off(body);
    let path = tail_path(layout, layout.parts.tail as f32);
    // A lizard's is keeled along its top.
    let ridge = match layout.parts.tail_shape {
        Tail::Plain => 1.14,
        _ => 1.0,
    };
    let mut ovals = Vec::new();
    for (length, shares) in ALONG.iter().enumerate() {
        let ((from, thick), (to, thin)) = (path[length], path[length + 1]);
        let way = |at: usize| (path[at + 1].0 - path[at].0).normalize_or(Vec3::NEG_Z);
        for &share in *shares {
            let along = match share > 0.0 {
                true => way(length),
                false => (way(length) + way(length - 1)).normalize_or(Vec3::NEG_Z),
            };
            let radius = thick + (thin - thick) * share;
            let shares = [0.9, 0.9, 1.0, ridge];
            ovals.push(Oval::new(from.lerp(to, share), along, radius, shares));
        }
    }
    loft(body, edge, &ovals, Vec::new(), true);
}
