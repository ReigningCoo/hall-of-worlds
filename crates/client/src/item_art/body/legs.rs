//! A body's legs and feet, by what it stands on: a person's heels down, a lizard's or a
//! dog's raised heels, hooves, or a bird's toes, webbed or not.

use bevy::prelude::*;
use shared::body::{Feet, Layout, Limb, Role};

use super::{Triangle, blob, limb, point};

/// One leg and its foot: its joints are the hip, the knee, the ankle and the ground
/// below it.
pub(super) fn build(triangles: &mut Vec<Triangle>, layout: &Layout, leg: &Limb, feet: Feet) {
    let joints: Vec<Vec3> = layout.joints(leg).into_iter().map(point).collect();
    if leg.role != Role::Leg || leg.bones.iter().flatten().count() != 3 {
        beast(triangles, leg, &joints, feet);
        return;
    }
    let [Some(upper), Some(lower), ..] = leg.bones else {
        return;
    };
    let (hip, knee, ankle) = (joints[0], joints[1], joints[joints.len() - 2]);
    let (thigh, knee_radius, calf, ankle_radius) = (
        upper.radius as f32,
        upper.end_radius as f32,
        lower.radius as f32,
        lower.end_radius as f32,
    );
    let mut path = vec![(hip, thigh), (knee, knee_radius)];
    match feet {
        Feet::Digitigrade => {
            let [_, knee, heel] = bend(layout, leg);
            path[1].0 = knee;
            path.push((heel, ankle_radius * 1.1));
            path.push((ball_of(layout, leg), ankle_radius));
        }
        _ => path.extend([(knee.lerp(ankle, 0.3), calf), (ankle, ankle_radius)]),
    }
    limb(triangles, &path);
    foot(triangles, layout, leg);
}

/// Where a leg of three bones goes: its hip, its knee and its heel or ankle. On the
/// balls of its feet, the knee is a little forwards and the heel raised well off the
/// ground behind it.
pub(super) fn bend(layout: &Layout, leg: &Limb) -> [Vec3; 3] {
    let joints: Vec<Vec3> = layout.joints(leg).into_iter().map(point).collect();
    let (hip, knee, ankle) = (joints[0], joints[1], joints[2]);
    if layout.parts.feet != Feet::Digitigrade {
        return [hip, knee, ankle];
    }
    let foot = leg.foot as f32;
    let knee = knee + Vec3::Z * foot * 0.35;
    let heel = Vec3::new(
        ankle.x,
        ankle.y + (knee.y - ankle.y) * 0.35,
        ankle.z - foot * 0.3,
    );
    [hip, knee, heel]
}

/// The ball of a raised foot.
pub(super) fn ball_of(layout: &Layout, leg: &Limb) -> Vec3 {
    let ankle = point(layout.joints(leg)[2]);
    let foot = leg.foot as f32;
    Vec3::new(ankle.x, ankle.y * 0.6, ankle.z + foot * 0.25)
}

/// The foot of a leg of three bones, from its heel or ankle.
pub(super) fn foot(triangles: &mut Vec<Triangle>, layout: &Layout, leg: &Limb) {
    let joints: Vec<Vec3> = layout.joints(leg).into_iter().map(point).collect();
    let [_, Some(lower), Some(_), ..] = leg.bones else {
        return;
    };
    let (knee, ankle, ankle_radius) = (joints[1], joints[2], lower.end_radius as f32);
    let foot = leg.foot as f32;
    // The foot along the ground below the ankle, three quarters of it in front.
    let (toes, heel) = (
        Vec3::new(ankle.x, 0.0, ankle.z + (foot * 0.75).floor()),
        Vec3::new(ankle.x, 0.0, ankle.z - (foot / 4.0).floor()),
    );
    match layout.parts.feet {
        Feet::Digitigrade => {
            let ball = ball_of(layout, leg);
            blob(
                triangles,
                Vec3::new(ball.x, ankle.y * 0.3, ball.z + foot * 0.2),
                Vec3::new(ankle_radius * 1.3, ankle.y * 0.3, foot * 0.3),
            );
        }
        Feet::Hooves => {
            // Widening down to the ground, a little forwards.
            limb(
                triangles,
                &[
                    (ankle, ankle_radius * 1.1),
                    (
                        Vec3::new(ankle.x, 0.0, ankle.z + foot * 0.08),
                        ankle_radius * 1.5,
                    ),
                ],
            );
        }
        Feet::Webbed => webbed(triangles, ankle, ankle_radius, foot),
        Feet::Talons => {
            // Three toes forwards and one back, thinning to their claws.
            let spread = ankle_radius * 1.2;
            for (across, forwards) in [
                (-spread, foot * 0.6),
                (0.0, foot * 0.7),
                (spread, foot * 0.6),
                (0.0, -foot * 0.3),
            ] {
                let tip = Vec3::new(ankle.x + across, 0.0, ankle.z + forwards);
                limb(
                    triangles,
                    &[(ankle, ankle_radius * 0.6), (tip, ankle_radius * 0.15)],
                );
            }
            spurs(
                triangles,
                knee,
                ankle,
                ankle_radius,
                layout.parts.spurs as f32,
            );
        }
        _ => {
            blob(
                triangles,
                Vec3::new(toes.x, ankle.y / 2.0, (toes.z + heel.z) / 2.0),
                Vec3::new(ankle_radius * 1.3, ankle.y / 2.0, (toes.z - heel.z) / 2.0),
            );
        }
    }
}

/// The spurs of a leg of three bones, if its owner has any.
pub(super) fn spurs_of(triangles: &mut Vec<Triangle>, layout: &Layout, leg: &Limb) {
    let joints = layout.joints(leg);
    let radius = leg.bones[1].map_or(0.0, |lower| lower.end_radius as f32);
    let (knee, ankle) = (point(joints[1]), point(joints[2]));
    spurs(triangles, knee, ankle, radius, layout.parts.spurs as f32);
}

/// A spur this long on the back of the shank, a little above the foot, pointing
/// back and a little in and up.
fn spurs(triangles: &mut Vec<Triangle>, knee: Vec3, ankle: Vec3, radius: f32, long: f32) {
    if long <= 0.0 {
        return;
    }
    let root = knee.lerp(ankle, 0.75) + Vec3::NEG_Z * radius * 0.6;
    let tip = root + Vec3::new(-root.x.signum() * long * 0.3, long * 0.2, -long);
    limb(triangles, &[(root, radius * 0.45), (tip, 1.5)]);
}

/// A water bird's foot: three toes spread forwards from the ankle, joined by webs to
/// near their tips, both faces drawn as a web is thin.
fn webbed(triangles: &mut Vec<Triangle>, ankle: Vec3, radius: f32, foot: f32) {
    let spread = foot * 0.45;
    let toes = [
        (-spread, foot * 0.6),
        (0.0, foot * 0.75),
        (spread, foot * 0.6),
    ]
    .map(|(across, forwards)| Vec3::new(ankle.x + across, 4.0, ankle.z + forwards));
    for tip in toes {
        limb(triangles, &[(ankle, radius * 0.5), (tip, radius * 0.15)]);
    }
    let heel = Vec3::new(ankle.x, 6.0, ankle.z + foot * 0.05);
    for pair in toes.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let (a, b) = (heel.lerp(a, 0.92), heel.lerp(b, 0.92));
        triangles.push([heel, a, b]);
        triangles.push([heel, b, a]);
    }
}

/// A beast's leg, bent at every joint down to its last above the ground, then a hoof
/// widening to the ground, a paw on it, or (with no foot) a leg tapering to a point.
fn beast(triangles: &mut Vec<Triangle>, leg: &Limb, joints: &[Vec3], feet: Feet) {
    let bones: Vec<_> = leg.bones.iter().flatten().collect();
    let Some(first) = bones.first() else {
        return;
    };
    let mut path = vec![(joints[0], first.radius as f32)];
    for (at, bone) in bones.iter().enumerate().take(bones.len() - 1) {
        path.push((joints[at + 1], bone.end_radius as f32));
    }
    limb(triangles, &path);
    let (ankle, radius) = path[path.len() - 1];
    let ground = joints[joints.len() - 1];
    let foot = leg.foot as f32;
    if leg.foot == 0 {
        limb(triangles, &[(ankle, radius), (ground, radius * 0.3)]);
    } else if feet == Feet::Hooves {
        limb(
            triangles,
            &[
                (ankle, radius),
                (ground + Vec3::Z * foot * 0.3, radius * 1.4),
            ],
        );
    } else {
        limb(triangles, &[(ankle, radius), (ground, radius * 0.9)]);
        blob(
            triangles,
            ground + Vec3::new(0.0, radius, foot * 0.25),
            Vec3::new(radius * 1.3, radius, foot * 0.5),
        );
    }
}
