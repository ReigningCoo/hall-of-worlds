//! Jointed legs: a stout hip out of the underside, then a thigh, a shin and a foot along
//! the leg's own bones, each a hard segment thickest near its top and pinched at its
//! joints, ending in two claws.

use bevy::prelude::*;
use shared::body::{Layout, Limb, Role, Side};

use super::super::Shaped;
use super::super::ovals::{Oval, through};
use super::{Kind, Made, Paint};

/// How a kind's legs are made.
struct Leg {
    /// Its segments' sizes, in the leg's own thickness there.
    thigh: f32,
    shin: f32,
    foot: f32,
    /// How much higher a segment is than it is wide.
    deep: f32,
    /// How far a thigh bows up, as a share of its length.
    bow: f32,
    /// Spines down each shin.
    spines: usize,
    corners: usize,
    /// How far its feet are from its shell's colour.
    feet: Option<Paint>,
}

const PLAIN: Leg = Leg {
    thigh: 1.1,
    shin: 1.1,
    foot: 1.0,
    deep: 1.15,
    bow: 0.05,
    spines: 0,
    corners: 6,
    feet: None,
};

fn of(kind: Kind) -> Leg {
    match kind {
        Kind::Ant => Leg {
            thigh: 1.0,
            shin: 0.95,
            corners: 5,
            ..PLAIN
        },
        Kind::Beetle => Leg {
            thigh: 1.25,
            shin: 1.15,
            deep: 1.3,
            spines: 3,
            ..PLAIN
        },
        Kind::Centipede => Leg {
            corners: 5,
            feet: Some(Paint::Towards([232, 176, 72], 0.75)),
            ..PLAIN
        },
        Kind::Scorpion => Leg {
            deep: 1.35,
            feet: Some(Paint::Towards([214, 178, 120], 0.35)),
            ..PLAIN
        },
        Kind::Spider => Leg {
            thigh: 1.25,
            shin: 1.25,
            foot: 1.2,
            bow: 0.09,
            ..PLAIN
        },
    }
}

/// A segment: how far along it each ring is, and how thick there.
const SEGMENT: [[f32; 2]; 6] = [
    [-0.03, 0.55],
    [0.06, 0.92],
    [0.3, 1.12],
    [0.75, 0.86],
    [0.94, 0.92],
    [1.02, 0.55],
];
/// How far below the middle of the body a hip comes out of it, and how far in, as shares
/// of the body's half sizes.
const HIP: [f32; 2] = [0.35, 0.5];

pub(super) fn build(made: &mut Made, layout: &Layout) {
    let shape = of(Kind::of(layout));
    let (mut left, mut feet, mut spines) = (Shaped::default(), Shaped::default(), Vec::new());
    let legs = layout.limbs().filter(|limb| limb.role == Role::JointedLeg);
    for leg in legs.filter(|limb| limb.side == Side::Left) {
        let joints = joints(layout, leg);
        let Some(&[hip, knee, ankle, ground]) = joints.first_chunk() else {
            continue;
        };
        let thick = |bone: usize| {
            leg.bones[bone].map_or([0.0; 2], |bone| {
                [bone.radius, bone.end_radius].map(|radius| radius as f32)
            })
        };
        let deep = layout.spine.chest.half.1 as f32;
        let inside = Vec3::new(hip.x * HIP[1], hip.y - deep * HIP[0], hip.z);
        let coxa = hip.lerp(knee, 0.14);
        left.add_shaped(segment([inside, coxa], [thick(0)[0] * 1.2; 2], 0.0, &shape));
        let sized = |bone: usize, share: f32| thick(bone).map(|radius| radius * share);
        left.add_shaped(segment(
            [hip.lerp(knee, 0.08), knee],
            sized(0, shape.thigh),
            shape.bow,
            &shape,
        ));
        left.add_shaped(segment([knee, ankle], sized(1, shape.shin), -0.02, &shape));
        let foot = match shape.feet {
            Some(_) => &mut feet,
            None => &mut left,
        };
        let r = thick(2)[0] * shape.foot;
        foot.add_shaped(segment(
            [ankle, ground.with_y(r * 0.5)],
            [r, r * 0.6],
            0.03,
            &shape,
        ));
        foot.add_hard(claws(ankle, ground, r));
        let along = ankle - knee;
        spines.extend((0..shape.spines).flat_map(|at| {
            let on = knee + along * (0.3 + 0.22 * at as f32);
            spine(
                on,
                along.normalize_or(Vec3::NEG_Y),
                thick(1)[0] * shape.shin,
            )
        }));
    }
    left.add_hard(spines);
    made.limbs.add_both(left);
    if let Some(paint) = shape.feet {
        let mut both = Shaped::default();
        both.add_both(feet);
        made.paint(both, paint);
    }
}

/// How far a kind's thighs bow up in their middle, as a share of their length.
pub(in crate::item_art) fn bow(layout: &Layout) -> f32 {
    of(Kind::of(layout)).bow
}

/// Where a leg bends, from its hip to the ground.
pub(in crate::item_art) fn joints(layout: &Layout, leg: &Limb) -> Vec<Vec3> {
    (layout.joints(leg).into_iter())
        .map(super::super::point)
        .collect()
}

/// A hard segment from one joint to the next, bowed up in its middle.
fn segment([from, to]: [Vec3; 2], [thick, thin]: [f32; 2], bow: f32, shape: &Leg) -> Shaped {
    let along = to - from;
    let top = match along.normalize_or(Vec3::X).y.abs() > 0.95 {
        true => Vec3::X,
        false => Vec3::Y,
    };
    let up = (top - along * top.dot(along) / along.length_squared().max(1.0)).normalize_or(top);
    let ovals = SEGMENT.map(|[share, size]| {
        let radius = (thick + (thin - thick) * share.clamp(0.0, 1.0)) * size;
        let bowed = up * along.length() * bow * (1.0 - (2.0 * share - 1.0).powi(2)).max(0.0);
        let on = from + along * share + bowed;
        Oval::new(
            on,
            along,
            top,
            radius / shape.deep.sqrt(),
            radius * shape.deep.sqrt(),
        )
    });
    through(&ovals, shape.corners, None, [true, true])
}

/// Two small claws where a foot meets the ground, pointing on outwards.
fn claws(ankle: Vec3, ground: Vec3, thick: f32) -> Vec<super::super::Triangle> {
    let out = (ground - ankle).with_y(0.0).normalize_or(Vec3::X);
    let aside = out.cross(Vec3::Y);
    let mut claws = Vec::new();
    for side in [-1.0, 1.0] {
        let root = ground.with_y(thick * 0.7);
        let tip = ground + (out * 2.2 + aside * side * 0.9) * thick;
        spike(&mut claws, root, tip, thick * 0.45);
    }
    claws
}

/// A pair of spines standing out of a shin.
fn spine(on: Vec3, along: Vec3, thick: f32) -> Vec<super::super::Triangle> {
    let aside = along
        .cross(Vec3::X.lerp(Vec3::Y, 0.3))
        .normalize_or(Vec3::Z);
    let mut spines = Vec::new();
    for side in [-1.0, 1.0] {
        let tip = on + (aside * side * 2.1 + along * 1.2) * thick;
        spike(
            &mut spines,
            on + aside * side * thick * 0.4,
            tip,
            thick * 0.4,
        );
    }
    spines
}

/// A thin point of three sides.
pub(super) fn spike(
    triangles: &mut Vec<super::super::Triangle>,
    root: Vec3,
    tip: Vec3,
    thick: f32,
) {
    let along = (tip - root).normalize_or(Vec3::Y);
    let across = along.any_orthonormal_vector();
    let up = along.cross(across);
    let ring = [0.0, 1.0, 2.0].map(|at: f32| {
        let (sin, cos) = (at * std::f32::consts::TAU / 3.0).sin_cos();
        root + (across * cos + up * sin) * thick
    });
    for at in 0..3 {
        triangles.push([ring[at], ring[(at + 1) % 3], tip]);
    }
}
