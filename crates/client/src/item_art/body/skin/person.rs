//! A people's skin (`body/person.rs`): the trunk, neck, shoulders and the tops of the
//! legs as solids, all a little inside the outline worn things are made to fit
//! (`outline.rs`), so the blends between them fill out to it.

use bevy::prelude::*;
use shared::body::{Layout, Limb, Role, Side};

use super::super::person::build::Build;
use super::super::{legs, point, trunk};
use super::Skin;
use super::beast_head::{beast_shape, neck_and_head};
use super::blend::{Blend, Solid};
use super::outline::Outline;
use super::rump::person_tail;
use super::solid::{Section, Tube};
use super::torso::Torso;

/// Whether a body is a people's: upright, with arms.
pub(in crate::item_art) fn is_person(layout: &Layout) -> bool {
    layout.spine.pitch < 45
        && !layout.parts.sprawl
        && layout.head.length > 0
        && (layout.limbs()).any(|limb| is_arm(limb) && has_bones(limb))
}

fn is_arm(limb: &Limb) -> bool {
    matches!(limb.role, Role::Arm | Role::WingArm)
}

/// Whether an arm or leg is a person's: three bones, the last its hand or foot.
pub(in crate::item_art::body) fn has_bones(limb: &Limb) -> bool {
    limb.bones.iter().flatten().count() == 3
}

/// How far down the upper arm and the thigh the body's skin is cut for the rest of the
/// limb: well clear of the trunk.
const ARM_CUT: f32 = 0.6;
const LEG_CUT: f32 = 0.45;
/// How much further down its solids go, so its surface is straight where it is cut.
const PAST_CUT: f32 = 0.16;

pub(in crate::item_art::body) fn cut_share(limb: &Limb) -> f32 {
    if is_arm(limb) { ARM_CUT } else { LEG_CUT }
}

/// Where an arm's or leg's upper bone runs, as it is drawn.
pub(in crate::item_art::body) fn upper_bone(layout: &Layout, limb: &Limb) -> (Vec3, Vec3) {
    if is_arm(limb) {
        let joints = layout.joints(limb);
        return (point(joints[0]), point(joints[1]));
    }
    let [hip, knee, _] = legs::bend(layout, limb);
    (hip, knee)
}

/// The left limb of these, as a person has it: where its upper bone runs, and the limb.
pub(super) fn upper(layout: &Layout, arm: bool) -> Option<(Vec3, Vec3, &Limb)> {
    let limb = layout.limbs().find(|limb| {
        let role = if arm {
            is_arm(limb)
        } else {
            limb.role == Role::Leg
        };
        role && limb.side == Side::Left && has_bones(limb)
    })?;
    let (from, to) = upper_bone(layout, limb);
    Some((from, to, limb))
}

impl Skin {
    /// The skin of a people's trunk, neck, shoulders and thighs.
    pub(in crate::item_art::body) fn person(layout: &Layout) -> Self {
        let mut blend = Blend::default();
        let torso = Torso::carved(layout, upper(layout, false).is_some());
        let hips = torso.hips();
        blend.add(Solid::Torso(Box::new(torso)), 1.0);
        let build = Build::of(layout);
        shoulders(&mut blend, layout, &build);
        if let Some((hip, knee, leg)) = upper(layout, false) {
            thigh(&mut blend, hip, knee, leg, build.leg[0]);
            buttock(&mut blend, hip, leg, hips);
        }
        match beast_shape(layout) {
            Some(shape) => neck_and_head(&mut blend, layout, &shape, build.neck),
            None => neck(&mut blend, layout, build.neck),
        }
        if let Some(tail) = person_tail(layout) {
            blend.add(tail.solid(), tail.soft());
        }
        blend.outline = Some(Outline::of(layout));
        Skin(blend)
    }
}

/// Up from inside the trunk, slimmer than collars fit it, into the head.
fn neck(blend: &mut Blend, layout: &Layout, full: f32) {
    let (root, chin) = (trunk::neck_root(layout), point(layout.chin()));
    let up = (chin - root).normalize_or(Vec3::Y);
    let thick = layout.neck.radius as f32 * full;
    let at = |along: Vec3, share: f32| Section::new(along, thick * share, thick * share);
    let sections = [
        at(root - up * thick * 0.4, 0.98),
        at(root.lerp(chin, 0.45), 0.94),
        at(chin + up * thick * 0.35, 0.9),
    ];
    blend.add(Solid::chain(&sections), thick * 0.7);
}

/// Tubes through these, the first round at its top, the last cut off at its end.
fn upper_limb(sections: &[Section]) -> Solid {
    let last = sections.len() - 2;
    let tubes = sections.windows(2).enumerate();
    let tubes = tubes.map(|(at, pair)| {
        let tube = Tube::new(pair[0], pair[1]);
        if at == last { tube.blunt() } else { tube }
    });
    Solid::Chain(tubes.collect())
}

/// The round of the shoulder and the upper arm to below where the arm is drawn from.
fn shoulders(blend: &mut Blend, layout: &Layout, build: &Build) {
    let Some((shoulder, elbow, arm)) = upper(layout, true) else {
        return;
    };
    let [Some(upper), Some(fore), ..] = arm.bones else {
        return;
    };
    let full = build.arm[0];
    let (thick, thin) = (upper.radius as f32 * full, fore.radius as f32 * 1.05 * full);
    let along = (elbow - shoulder).normalize_or(Vec3::NEG_Y);
    let at = |share: f32, of: f32| {
        let round = (thick + (thin - thick) * share) * of;
        Section::new(shoulder.lerp(elbow, share), round, round)
    };
    let sections = [
        Section::new(shoulder + along * thick * 0.42, thick * 1.02, thick * 1.02),
        at(0.27, 0.96),
        at(0.45, 0.94),
        at(ARM_CUT + PAST_CUT, 0.94),
    ];
    blend.add(upper_limb(&sections), thick * 0.9);
    // From the neck out to it, so a slight body's arms still hang from its shoulders.
    let root = trunk::neck_root(layout).lerp(shoulder, 0.3) + along * thick * 1.15;
    let sections = [
        Section::new(root, thick * 0.66, thick * 0.66),
        Section::new(shoulder + along * thick * 0.95, thick * 0.74, thick * 0.74),
    ];
    blend.add(Solid::chain(&sections), thick * 0.4);
}

/// From the hip to below where the leg is drawn from.
fn thigh(blend: &mut Blend, hip: Vec3, knee: Vec3, leg: &Limb, full: f32) {
    let Some(bone) = leg.bones[0] else {
        return;
    };
    let (thick, thin) = (bone.radius as f32 * full, bone.end_radius as f32 * full);
    let at = |share: f32, of: f32| {
        let round = (thick + (thin - thick) * share) * of;
        Section::new(hip.lerp(knee, share), round, round)
    };
    let sections = [at(0.06, 0.78), at(0.24, 0.94), at(LEG_CUT + PAST_CUT, 0.94)];
    blend.add(upper_limb(&sections), thick * 0.6);
}

/// Half of the seat, standing out behind the thigh; `hips` how far the trunk's outline
/// is behind the hips.
fn buttock(blend: &mut Blend, hip: Vec3, leg: &Limb, hips: f32) {
    let thick = leg.bones[0].map_or(0.0, |bone| bone.radius as f32);
    let half = Vec3::new(thick * 0.88, thick * 0.8, hips * 0.6);
    let middle = Vec3::new(hip.x * 0.86, hip.y + thick * 0.14, hip.z - hips * 0.37);
    blend.add(Solid::Ball(middle, half), thick * 0.5);
}

/// Which of these points above the knees (a taur's waist) is furthest out of the outline, and how far.
#[cfg(test)]
pub(in crate::item_art::body) fn furthest_out<'a>(
    layout: &Layout,
    points: impl Iterator<Item = &'a Vec3>,
) -> (f32, Vec3) {
    let outline = Outline::of(layout);
    // A taur's upper body begins inside its lower one.
    let waist = layout.spine.base[1] + layout.spine.waist.along;
    let low = upper(layout, false).map_or(waist as f32, |(_, knee, _)| knee.y);
    points
        .filter(|at| at.y > low + 5.0)
        .map(|at| (outline.outside(Vec3::new(at.x.abs(), at.y, at.z)), *at))
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .expect("points")
}
