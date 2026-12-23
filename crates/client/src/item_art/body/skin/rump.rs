//! Where a tail grows out of the rump: its root, thick where it leaves the croup and
//! thinning into the tail drawn on from it (`tail.rs`).

use bevy::prelude::*;
use shared::body::{Layout, Tail, Wings};

use super::super::tail::tail_path;
use super::blend::{Blend, Solid};
use super::solid::{Section, Tube};

/// How far along the tail's first bone its root reaches.
const REACH: f32 = 0.45;

pub(super) fn tail_root(blend: &mut Blend, layout: &Layout) {
    let long = layout.parts.tail as f32;
    if long <= 0.0 || matches!(layout.parts.tail_shape, Tail::Fan | Tail::Sickle) {
        return;
    }
    let [(root, thick), (next, thin), ..] = tail_path(layout, long);
    // A stub of a tail (a bear's) has no more root than tail.
    let (thick, thin) = (thick.min(long * 0.25), thin.min(long * 0.25));
    let rings = &layout.spine.rings;
    let inside = (rings[1].along - rings[0].along) as f32;
    let axes = super::super::trunk::Axes::of(layout);
    let end = root.lerp(next, REACH);
    let slim = thick + (thin - thick) * REACH;
    let sections = [
        Section::new(root + axes.along * inside * 0.6, thick * 2.0, thick * 1.5),
        Section::new(root, thick * 1.3, thick * 1.25),
        Section::new(end, slim * 0.9, slim * 0.9),
    ];
    blend.add(Solid::chain(&sections), thick * 1.6);
}

/// Where the skin of a people with a tail is cut for it to go on from (`person/tail.rs`).
#[derive(Clone, Copy, Debug)]
pub(in crate::item_art::body) struct TailRoot {
    /// The tail's root, inside the back, and the way out along it.
    pub(in crate::item_art::body) at: Vec3,
    pub(in crate::item_art::body) along: Vec3,
    pub(in crate::item_art::body) cut: Vec3,
    /// How thick it is at the root.
    pub(in crate::item_art::body) thick: f32,
    /// Where its first length ends and how thick it is there.
    pub(super) end: (Vec3, f32),
}

/// How far along its first length a people's tail is cut from their skin.
const CUT: f32 = 0.55;
/// The shortest a tail grown out of the back is, in how thick it is.
const SHORTEST: f32 = 5.0;

/// `None` for a people without such a tail, or with a stub of one (while changing shape).
pub(in crate::item_art::body) fn person_tail(layout: &Layout) -> Option<TailRoot> {
    let parts = &layout.parts;
    let long = parts.tail as f32;
    let other = parts.sting || parts.abdomen > 0 || parts.wings == Wings::Arms;
    if long <= 0.0 || other || !matches!(parts.tail_shape, Tail::Plain | Tail::Tufted) {
        return None;
    }
    let [(at, thick), end, ..] = tail_path(layout, long);
    (long > thick * SHORTEST).then(|| TailRoot {
        at,
        along: (end.0 - at).normalize_or(Vec3::NEG_Z),
        cut: at.lerp(end.0, CUT),
        thick,
        end,
    })
}

impl TailRoot {
    fn thick_at(&self, share: f32) -> f32 {
        self.thick + (self.end.1 - self.thick) * share
    }

    /// It flowing out of the back, wide at first.
    pub(super) fn solid(&self) -> Solid {
        let at = |share: f32, of: f32| {
            let round = self.thick_at(share) * of;
            Section::new(self.at.lerp(self.end.0, share), round * 0.92, round)
        };
        let sections = [at(0.0, 1.7), at(0.24, 1.3), at(0.45, 1.0), at(0.85, 0.98)];
        let tubes = sections.windows(2).map(|pair| Tube::new(pair[0], pair[1]));
        Solid::Chain(tubes.collect())
    }

    /// How soft its join with the back is.
    pub(super) fn soft(&self) -> f32 {
        self.thick * 1.3
    }

    /// How far a point is from its middle line, on from its root.
    pub(in crate::item_art::body) fn off(&self, at: Vec3) -> f32 {
        let along = (at - self.at).dot(self.along).max(0.0);
        at.distance(self.at + self.along * along)
    }

    /// How far a point is outside the room it takes up behind the hips.
    pub(in crate::item_art::body) fn outside(&self, at: Vec3) -> f32 {
        let from = at - self.at;
        let share = (from.dot(self.along) / self.at.distance(self.end.0)).clamp(0.0, 1.0);
        let round = self.thick_at(share) * (2.3 - 1.2 * (share * 2.0).min(1.0));
        at.distance(self.at.lerp(self.end.0, share)) - round
    }
}

/// Whether a place on a people is at the root of its tail or on it, which comes out
/// through whatever it wears.
#[cfg(test)]
pub(in crate::item_art) fn by_the_tail(layout: &Layout, at: Vec3) -> bool {
    person_tail(layout).is_some_and(|tail| {
        let behind = (at - tail.at).dot(tail.along) > -tail.thick;
        behind && tail.off(at) < tail.thick * 2.6
    })
}
