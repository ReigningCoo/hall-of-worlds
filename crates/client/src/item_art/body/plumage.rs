//! A birdfolk's feathers: arms that are wings, folded along themselves as they hang,
//! with long flight feathers from the hand and forearm under two rows of short ones, so
//! that a raised arm spreads them; and a tail of a few broad ones held low behind.

use bevy::prelude::*;
use shared::body::{Layout, Limb, Role, Side, Wings};

use super::trunk::Axes;
use super::{Colours, Shaped, Triangle, birds, point, wings};

/// A row of feathers along an arm: how many; from where to where, in its bones; how long
/// they are at both ends, in the upper arm's length; how wide, as a share of that; how far
/// off the arm they lie, in its thickness; and how light they are at the root and the tip.
struct Row {
    count: usize,
    from: f32,
    to: f32,
    long: [f32; 2],
    wide: f32,
    off: f32,
    light: [u8; 2],
}

const ROWS: [Row; 3] = [
    // Flight feathers.
    Row {
        count: 13,
        from: 0.45,
        to: 2.9,
        long: [0.72, 1.3],
        wide: 0.13,
        off: 0.25,
        light: [226, 176],
    },
    // Coverts over their roots.
    Row {
        count: 10,
        from: 0.3,
        to: 2.55,
        long: [0.45, 0.6],
        wide: 0.2,
        off: 0.6,
        light: [242, 208],
    },
    Row {
        count: 8,
        from: 0.15,
        to: 2.2,
        long: [0.28, 0.3],
        wide: 0.38,
        off: 0.9,
        light: [255, 236],
    },
];

/// Feathers from one side of the tail's middle to the other.
const TAIL: usize = 5;

/// Every feather a body has, those of wing-arms shaded, each colour a share of the
/// feathers' own.
///
/// Leather wings beside four legs, or walked on, come with it, in these colours outright (a dragon's
/// feathers are `PAINTED`).
pub(in crate::item_art) fn plumage(layout: &Layout, colours: &Colours) -> Shaped {
    if layout.parts.wings.fingered() > 0 {
        return wings::build(layout, colours);
    }
    if layout.parts.wings != Wings::Arms {
        return birds::feathers(layout);
    }
    let mut feathers = Shaped::default();
    for side in Side::BOTH {
        if let Some(arm) = layout.limb(Role::WingArm, side) {
            wing(&mut feathers, layout, arm);
        }
    }
    feathers
}

/// The joints of every wing that opens as its body flies, each after the one it hangs from.
pub(in crate::item_art) fn wing_joints(layout: &Layout) -> Vec<birds::WingJoint> {
    match layout.parts.wings.fingered() {
        0 if layout.parts.wings.folding() => birds::wing_joints(layout),
        0 => Vec::new(),
        _ => wings::wing_joints(layout),
    }
}

/// The tail of a body whose arms are wings.
pub(super) fn tail(layout: &Layout) -> Shaped {
    let mut feathers = Shaped::default();
    let long = layout.parts.tail as f32;
    if layout.parts.wings != Wings::Arms || long <= 0.0 {
        return feathers;
    }
    let axes = Axes::of(layout);
    let deep = layout.spine.hips.half.1 as f32;
    let root = axes.at(deep * 0.35) - Vec3::Z * deep * 0.55;
    for at in 0..TAIL {
        let across = at as f32 / (TAIL - 1) as f32 * 2.0 - 1.0;
        // The middle ones on top.
        let up = 1.0 - across.abs();
        let way = Vec3::new(across * 0.5, -0.5, -0.86).normalize();
        let from = root + Vec3::new(across * deep * 0.4, up * 5.0, 0.0);
        let feather = Feather {
            from,
            way,
            out: Vec3::new(across * 0.4, 0.86, -0.5).normalize(),
            long: long * (1.15 + up * 0.25),
            half: long * 0.24,
        };
        feather.add(&mut feathers, [236, 188]);
    }
    feathers
}

fn wing(feathers: &mut Shaped, layout: &Layout, arm: &Limb) {
    let [Some(upper), ..] = arm.bones else {
        return;
    };
    let joints: Vec<Vec3> = layout.joints(arm).into_iter().map(point).collect();
    let (reach, thick) = (upper.span as f32, upper.radius as f32);
    let side = arm.side.sign() as f32;
    for row in &ROWS {
        for at in 0..row.count {
            let share = at as f32 / (row.count - 1) as f32;
            let along = row.from + (row.to - row.from) * share;
            let bone = (along as usize).min(joints.len() - 2);
            let on = joints[bone].lerp(joints[bone + 1], along - bone as f32);
            // From back off the arm by the shoulder to nearly on along it at the hand.
            let down = 0.72 + 0.28 * share;
            let way = Vec3::new(side * 0.1, -down, -(1.05 - down * 0.85)).normalize();
            let off = thick * row.off + share * 4.0;
            let feather = Feather {
                from: on + Vec3::new(side * off, 0.0, -thick * 0.35),
                way,
                out: Vec3::X * side,
                long: reach * (row.long[0] + (row.long[1] - row.long[0]) * share * share),
                half: reach * row.long[1] * row.wide,
            };
            feather.add(feathers, row.light);
        }
    }
}

struct Feather {
    from: Vec3,
    way: Vec3,
    /// Out of its upper face.
    out: Vec3,
    long: f32,
    half: f32,
}

impl Feather {
    /// A rounded blade bowed over its shaft, seen from both sides, its end darker.
    fn add(&self, feathers: &mut Shaped, light: [u8; 2]) {
        let across = self.way.cross(self.out).normalize_or(Vec3::X);
        let at = |along: f32, side: f32| {
            let bow = self.half * 0.3 * (1.0 - side.abs()) - self.half * 0.25 * along * along;
            self.from + self.way * along * self.long + across * side * self.half + self.out * bow
        };
        let (root, tip) = (at(0.0, 0.0), at(1.0, 0.0));
        let [a, b, c] = [at(0.3, -0.85), at(0.3, 0.0), at(0.3, 0.85)];
        let [d, e, f] = [at(0.8, -0.95), at(0.8, 0.0), at(0.8, 0.95)];
        let inner = [
            [root, a, b],
            [root, b, c],
            [a, d, e],
            [a, e, b],
            [b, e, f],
            [b, f, c],
        ];
        let outer = [[d, tip, e], [e, tip, f]];
        for (part, light) in [(&inner[..], light[0]), (&outer[..], light[1])] {
            let both = |face: &Triangle| [*face, [face[0], face[2], face[1]]];
            feathers.add_smooth(part.iter().flat_map(both).collect());
            feathers.paint([light; 3]);
        }
    }
}
