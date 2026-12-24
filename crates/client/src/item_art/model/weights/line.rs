//! A snake's or a fish's bones lie in one row from its tail to its nose: a point goes by how far
//! along the row it is alone, passing evenly from each bone to the next over about the
//! length of one, so its body bends in smooth curves, never pinched at a joint.

use bevy::prelude::*;
use shared::body::Layout;

use super::{MOST, Weights};
use crate::common::Rig;
use crate::common::rig::JointRole;
use crate::item_art::body::{is_fish, is_snake};

/// How much of the shorter bone either side of a joint it passes over.
const PASSES: f32 = 0.95;

pub(super) struct Line {
    /// Its joints from the tail to the head.
    joints: Vec<u16>,
    /// Between each and the next, how far along (`z`) it is and how long the passing.
    between: Vec<(f32, f32)>,
}

impl Line {
    /// `None` for a body that isn't a snake's or a fish's, or one changing into or out of one.
    pub(super) fn of(rig: &Rig, layout: &Layout) -> Option<Self> {
        let in_row = (rig.joints.iter())
            .all(|joint| !matches!(joint.role, JointRole::Limb(_) | JointRole::Feathered(_)));
        if !(is_snake(layout) || is_fish(layout)) || !in_row {
            return None;
        }
        let ends = |at: usize| {
            let joint = &rig.joints[at];
            let (a, b) = (joint.from.z, joint.to.z);
            (a.min(b), a.max(b))
        };
        let mut order: Vec<usize> = (0..rig.joints.len()).collect();
        order.sort_by(|&a, &b| ends(a).0.total_cmp(&ends(b).0));
        let long = |at: usize| (ends(at).1 - ends(at).0).max(1.0);
        Some(Line {
            between: (order.windows(2))
                .map(|pair| (ends(pair[1]).0, long(pair[0]).min(long(pair[1])) * PASSES))
                .collect(),
            joints: order.into_iter().map(|at| at as u16).collect(),
        })
    }

    pub(super) fn at(&self, at: Vec3) -> Weights {
        let mut weights: Weights = ([0; MOST], [1.0, 0.0, 0.0, 0.0]);
        weights.0[0] = self.joints[0];
        for (place, (from, wide)) in self.between.iter().enumerate() {
            let share = ((at.z - from) / wide + 0.5).clamp(0.0, 1.0);
            let share = share * share * (3.0 - 2.0 * share);
            if share <= 0.0 {
                break;
            }
            let (now, next) = (self.joints[place], self.joints[place + 1]);
            weights = match share < 1.0 {
                true => ([now, next, 0, 0], [1.0 - share, share, 0.0, 0.0]),
                false => ([next, 0, 0, 0], [1.0, 0.0, 0.0, 0.0]),
            };
        }
        weights
    }
}
