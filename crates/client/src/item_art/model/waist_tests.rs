//! Raising an arm moves a people's shoulder and nothing at its waist or below: an
//! elbow hangs beside the waist, so by the nearest bone alone a waistband would go up
//! with it.

use shared::body::{Frame, Layout, Role};
use shared::creature::CreatureKind;
use shared::gender::Gender;

use super::pieces::{Bends, Pieces, pieces};
use super::rig::rig_of;
use super::weights::{Weigher, Weights};
use super::*;
use crate::animation::{Moment, joints_for_tests};
use crate::common::Rig;
use crate::common::rig::JointRole;
use crate::item_art::tests::people_sheets::{is_people, look_as, sets};

/// Every people on two legs, a man and a woman, bare and in every set.
fn everyone() -> impl Iterator<Item = (String, CreatureKind, Pieces)> {
    let two_legged = |kind: &CreatureKind| {
        is_people(*kind) && Layout::of(*kind).is_some_and(|layout| layout.upper.is_none())
    };
    let kinds = CreatureKind::ALL.into_iter().filter(two_legged);
    let bodies = kinds.flat_map(|kind| [(kind, Gender::Male), (kind, Gender::Female)]);
    bodies.flat_map(|(kind, sex)| {
        let bare = ("bare".to_string(), Vec::new());
        ([bare].into_iter().chain(sets::all())).map(move |(set, worn)| {
            let built = pieces(&look_as(kind, sex, &worn)).expect("a body");
            (format!("{kind:?} {sex:?} {set}"), kind, built)
        })
    })
}

/// How much of a point moves with any bone of the arms.
fn with_arms(rig: &Rig, (joints, weights): Weights) -> f32 {
    (joints.iter().zip(weights))
        .filter(|(joint, _)| {
            let role = rig.joints[usize::from(**joint)].role;
            matches!(role, JointRole::Limb(Role::Arm | Role::WingArm))
        })
        .map(|(_, weight)| weight)
        .sum()
}

/// The corners of the pieces that bend this way.
fn corners(built: &Pieces, bends: Bends) -> Vec<Vec3> {
    (built.pieces.iter())
        .filter(|piece| piece.bends == bends)
        .flat_map(|piece| piece.shaped.triangles.iter().flatten().copied())
        .collect()
}

#[test]
fn nothing_at_the_waist_or_below_moves_with_an_arm() {
    let mut wrong = Vec::new();
    for (name, kind, built) in everyone() {
        let rig = rig_of(&built.layout);
        let weigher = Weigher::of(&rig, &built.layout, built.grips);
        let (frame, _) = Layout::of(kind)
            .and_then(|layout| layout.worn_frame())
            .expect("a frame");
        let size = Frame::usual_height(kind) as f32 / frame.height as f32;
        let waist = frame.waist as f32 * size;
        let most = (corners(&built, Bends::Body).into_iter())
            .filter(|at| at.y <= waist)
            .map(|at| (with_arms(&rig, weigher.body_at(at)), at))
            .max_by(|a, b| a.0.total_cmp(&b.0));
        let (share, at) = most.expect("something below its waist");
        if share > 0.0 {
            wrong.push(format!("{name}: {share:.2} at {at}, waist {waist:.0}"));
        }
    }
    assert!(wrong.is_empty(), "moved by an arm:\n{}", wrong.join("\n"));
}

/// Where a sleeve or an arm's skin goes on from the body, both still meet.
#[test]
fn the_shoulders_seam_stays_closed_when_an_arm_is_raised() {
    let mut wrong = Vec::new();
    for (name, _, built) in everyone() {
        let rig = rig_of(&built.layout);
        let weigher = Weigher::of(&rig, &built.layout, built.grips);
        let joints = joints_for_tests(&rig, Moment::Reaching(1.55));
        let moved = |at: Vec3, (with, weights): Weights| -> Vec3 {
            (with.iter().zip(weights))
                .map(|(joint, weight)| joints[usize::from(*joint)].transform_point3(at) * weight)
                .sum()
        };
        let key = |at: Vec3| (at * 10.0).round().as_ivec3();
        let body: std::collections::HashSet<IVec3> =
            corners(&built, Bends::Body).into_iter().map(key).collect();
        let arms = corners(&built, Bends::Arms);
        let shared: Vec<Vec3> = (arms.into_iter())
            .filter(|at| body.contains(&key(*at)))
            .collect();
        assert!(!shared.is_empty(), "{name}: no seam");
        let most = (shared.into_iter())
            .map(|at| {
                (
                    moved(at, weigher.body_at(at)).distance(moved(at, weigher.arms_at(at))),
                    at,
                )
            })
            .max_by(|a, b| a.0.total_cmp(&b.0));
        let (gap, at) = most.expect("a seam");
        if gap > 1.0 {
            wrong.push(format!("{name}: {gap:.1} mm at {at}"));
        }
    }
    assert!(wrong.is_empty(), "open:\n{}", wrong.join("\n"));
}
