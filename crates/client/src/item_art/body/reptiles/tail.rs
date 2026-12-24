//! A reptile's tail: along the path its bones have (`tail_path`), in a curve, thick at
//! the hips. Its root is in the skin (`skin/reptile.rs`), the rest goes on from there.

use bevy::prelude::*;
use shared::body::Layout;

use super::super::ovals::{Oval, through};
use super::super::tail::tail_path;
use super::super::{Shaped, Skin};
use super::kinds::Kind;

/// Where it leaves the skin, on which its first two ovals lie.
const LEAVES: [f32; 2] = [0.1, 0.18];
const OVALS: usize = 24;
const CORNERS: usize = 10;

/// Where a tail runs and how thick it is.
pub(in crate::item_art::body) struct TailLine {
    path: [(Vec3, f32); 4],
    sizes: &'static [[f32; 3]],
    /// The trunk's half width and height.
    trunk: (f32, f32),
}

impl TailLine {
    pub(in crate::item_art::body) fn of(layout: &Layout) -> Option<Self> {
        let long = layout.parts.tail as f32;
        let rings = &layout.spine.rings;
        let most = |of: fn(&shared::body::Ring) -> i32| rings.iter().map(of).max().unwrap_or(0);
        (long > 0.0).then(|| TailLine {
            path: tail_path(layout, long),
            sizes: Kind::of(layout).tail,
            trunk: (
                most(|ring| ring.half) as f32,
                most(|ring| ring.belly + ring.back) as f32 / 2.0,
            ),
        })
    }

    /// It across, this share of the way to its tip.
    pub(in crate::item_art::body) fn oval(&self, share: f32) -> Oval {
        let [across, high] = self.size(share);
        // Never in the ground.
        let at = |share: f32| {
            let on = self.middle(share.clamp(0.0, 1.0));
            on.with_y(on.y.max(self.size(share)[1] + 3.0))
        };
        let along = at(share + 0.03) - at(share - 0.03);
        Oval::new(at(share), along, Vec3::Y, across, high)
    }

    fn size(&self, share: f32) -> [f32; 2] {
        let next = (self.sizes.iter())
            .position(|size| size[0] > share)
            .unwrap_or(self.sizes.len() - 1)
            .max(1);
        let (a, b) = (self.sizes[next - 1], self.sizes[next]);
        let t = ((share - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0);
        let mix = |at: usize| a[at] + (b[at] - a[at]) * t;
        [mix(1) * self.trunk.0, mix(2) * self.trunk.1]
    }

    /// A curve through the ends of its bones.
    fn middle(&self, share: f32) -> Vec3 {
        let along = share * 3.0;
        let bone = (along as isize).min(2);
        let t = along - bone as f32;
        let at = |bone: isize| self.path[bone.clamp(0, 3) as usize].0;
        let [a, b, c, d] = [bone - 1, bone, bone + 1, bone + 2].map(at);
        (b * 2.0
            + (c - a) * t
            + (a * 2.0 - b * 5.0 + c * 4.0 - d) * t * t
            + (b * 3.0 - a - c * 3.0 + d) * t * t * t)
            * 0.5
    }

    /// How far along it the nearest place to a point is, going by how far back it is.
    pub(in crate::item_art::body) fn share(&self, at: Vec3) -> f32 {
        let (root, tip) = (self.path[0].0.z, self.path[3].0.z);
        ((root - at.z) / (root - tip).max(1.0)).clamp(-1.0, 1.0)
    }
}

/// What the skin leaves of it.
pub(super) fn build(body: &mut Shaped, layout: &Layout, skin: &Skin) {
    let Some(line) = TailLine::of(layout) else {
        return;
    };
    let [first, second] = LEAVES;
    let mut ovals = vec![line.oval(first).on_skin(), line.oval(second).on_skin()];
    ovals.extend((1..=OVALS).map(|at| {
        // Closer together at first.
        let t = at as f32 / OVALS as f32;
        line.oval(second + (1.0 - second) * t.powf(1.1))
    }));
    body.add_shaped(through(&ovals, CORNERS, Some(skin), [false, true]));
}
