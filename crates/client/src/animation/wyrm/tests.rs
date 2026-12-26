use bevy::prelude::*;
use shared::ability::Ability;
use shared::creature::CreatureKind;

use super::*;
use crate::common::{Acting, Rig};
use crate::item_art::rig_for_tests;

const FRAME: f32 = 1.0 / 30.0;

fn wyrm() -> (Rig, Bones) {
    let rig = rig_for_tests(CreatureKind::Wyrm);
    let bones = Bones::of(&rig).expect("a wyrm");
    (rig, bones)
}

/// Where each joint of its model comes to be.
fn placed(rig: &Rig, pose: &Pose) -> Vec<Mat4> {
    let mut placed: Vec<Mat4> = Vec::new();
    for (at, joint) in rig.joints.iter().enumerate() {
        let lift = joint.parent.map_or(pose.lift, |_| Vec3::ZERO);
        let local = Mat4::from_rotation_translation(pose.turns[at], rig.rest_local(at) + lift);
        placed.push(joint.parent.map_or(local, |parent| placed[parent] * local));
    }
    placed
}

fn head_at(rig: &Rig, bones: &Bones, pose: &Pose) -> Vec3 {
    placed(rig, pose)[bones.head.joint].w_axis.truncate()
}

fn posed(rig: &Rig, bones: &Bones, walker: &Walker) -> Pose {
    let mut shown = Pose::rest(rig.joints.len());
    pose(&mut shown, bones, walker);
    shown
}

fn about(now: f32) -> About<'static> {
    About {
        acting: None,
        harmed: false,
        gripping: false,
        prey: None,
        seconds: FRAME,
        now,
        act: None,
        still: false,
    }
}

#[test]
fn only_a_wyrm_is_one() {
    for kind in [CreatureKind::Python, CreatureKind::Drake, CreatureKind::Eel] {
        assert!(Bones::of(&rig_for_tests(kind)).is_none(), "{kind:?}");
    }
    let (_, bones) = wyrm();
    assert!(bones.row.len() > 16 && bones.long() > 7000.0);
}

#[test]
fn its_bones_are_where_its_shape_says() {
    let (rig, bones) = wyrm();
    let mut walker = Walker::new(0.4);
    walker.wyrm.held = 1.0;
    let shape = wound(&bones, &lying(&bones, &walker), &walker.wyrm);
    let mut pose = Pose::rest(rig.joints.len());
    shape.onto(&mut pose, &bones, 0.0);
    let placed = placed(&rig, &pose);
    let ends = shape.ends(&bones);
    for (at, bone) in bones.row.iter().enumerate().skip(1) {
        // Each hangs from the back end of the one in front, but for the tail, thinner and
        // on the ground too, which starts below it.
        let before = rig.joints[bones.row[at - 1].joint].to;
        let below = match at {
            1 => 0.0,
            _ => rig.joints[bone.joint].from.distance(before),
        };
        let gap = placed[bone.joint].w_axis.truncate().distance(ends[at]);
        assert!(gap < below + 40.0, "{at}: {gap}");
    }
}

#[test]
fn it_lies_on_the_ground_over_its_place_and_never_folds() {
    let (rig, bones) = wyrm();
    for (step, going) in (0..16).flat_map(|step| [(step, 0.0), (step, 1.0)]) {
        let mut walker = Walker::new(0.0);
        walker.phase = step as f32 / 16.0;
        walker.wyrm.going = going;
        let shape = lying(&bones, &walker);
        assert!(shape.row.iter().all(|way| way.up == 0.0));
        for pair in shape.row.windows(2) {
            let bend = (pair[1].yaw - pair[0].yaw).abs();
            assert!(bend < 0.9, "{step} {going}: {bend}");
        }
        let middle = shape.ends(&bones).iter().sum::<Vec3>() / (bones.row.len() + 1) as f32;
        assert!(middle.with_y(0.0).length() < 1.0);
        // Its head holds its way.
        let turns = posed(&rig, &bones, &walker).turns;
        assert!(turns[0].angle_between(Quat::IDENTITY) < 0.01);
    }
}

#[test]
fn struck_at_it_rears_and_after_a_while_sinks_down_again() {
    let (rig, bones) = wyrm();
    let mut walker = Walker::new(0.0);
    let low = head_at(&rig, &bones, &posed(&rig, &bones, &walker)).y;
    let mut now = 0.0;
    let mut go = |walker: &mut Walker, seconds: f32, harmed: bool| {
        for _ in 0..(seconds / FRAME) as usize {
            now += FRAME;
            let about = About {
                harmed,
                ..about(now)
            };
            takes(walker, &about);
        }
    };
    go(&mut walker, 1.0, true);
    let high = head_at(&rig, &bones, &posed(&rig, &bones, &walker)).y;
    assert!(high > low + 700.0, "{low} {high}");
    go(&mut walker, 3.0, false);
    assert_eq!(walker.wyrm.roused, 1.0);
    go(&mut walker, 6.0, false);
    assert_eq!(walker.wyrm.roused, 0.0);
}

#[test]
fn it_strikes_down_and_forwards() {
    let (rig, bones) = wyrm();
    let mut walker = Walker::new(0.0);
    walker.wyrm.roused = 1.0;
    let mut at = |stroke| {
        walker.wyrm.bite = (1.0, stroke);
        head_at(&rig, &bones, &posed(&rig, &bones, &walker))
    };
    let (back, struck) = (at(0.0), at(1.0));
    assert!(struck.z > back.z + 300.0, "{back} {struck}");
    assert!(
        struck.y < back.y - 200.0 && struck.y > 0.0,
        "{back} {struck}"
    );
}

#[test]
fn it_winds_round_whoever_is_before_it_without_going_through_them() {
    let (_, bones) = wyrm();
    let mut walker = Walker::new(0.0);
    walker.wyrm.held = 1.0;
    let lies = lying(&bones, &walker);
    let ends = wound(&bones, &lies, &walker.wyrm).ends(&bones);
    let round: Vec<Vec3> = ends[..9].to_vec();
    let held = (round.iter().sum::<Vec3>() / round.len() as f32).with_y(0.0);
    for at in &ends {
        // Its middle line is a body's half width and a person's from them.
        let apart = at.with_y(0.0).distance(held);
        assert!(apart > 420.0, "{at} {apart}");
    }
    assert!(ends[0].y > ends[8].y + 300.0, "it lies over itself");
}

#[test]
fn it_throws_its_coils_and_keeps_them_while_it_grips() {
    let coils = (0..8)
        .find(|&nth| {
            CreatureKind::Wyrm.natural_attack(u64::from(nth)) == shared::combat::Natural::Coils
        })
        .unwrap();
    let acting = Acting {
        ability: Ability::Attack,
        started: 0.0,
        lands: 0.8,
        ready: 2.0,
        nth: coils,
        chained: false,
    };
    let mut walker = Walker::new(0.0);
    let mut most = 0.0_f32;
    for frame in 0..120 {
        let now = frame as f32 * FRAME;
        let about = About {
            acting: Some(&acting),
            ..about(now)
        };
        takes(&mut walker, &about);
        most = most.max(walker.wyrm.held);
        assert!(now > 0.75 || walker.wyrm.held == 0.0);
    }
    // Thrown, and let go again as it held nobody.
    assert!(most > 0.2 && walker.wyrm.held < most, "{most}");
    for frame in 0..60 {
        let about = About {
            gripping: true,
            ..about(4.0 + frame as f32 * FRAME)
        };
        takes(&mut walker, &about);
    }
    assert_eq!(walker.wyrm.held, 1.0);
}

#[test]
fn dead_it_lies_on_its_side_with_its_head_down() {
    let (rig, bones) = wyrm();
    let walker = Walker::new(0.0);
    let mut pose = Pose::rest(rig.joints.len());
    dying(&mut pose, &bones, &walker, 1.0);
    let placed = placed(&rig, &pose);
    for bone in &bones.row {
        let up = placed[bone.joint].transform_vector3(Vec3::Y);
        assert!(up.y < 0.0 && up.y > -0.6, "{up}");
    }
    let alive = head_at(&rig, &bones, &posed(&rig, &bones, &walker));
    assert!(head_at(&rig, &bones, &pose).y < alive.y);
}

#[test]
fn it_winds_round_the_nearest_before_it_wherever_they_stand() {
    use crate::view3d::MODEL_SCALE;
    let at = Vec3::new(50.0, 0.0, 20.0);
    // Facing along +x.
    let angle = std::f32::consts::FRAC_PI_2;
    let others = [
        at,
        at - Vec3::X * 1000.0 * MODEL_SCALE,
        at + Vec3::new(3000.0, 0.0, -400.0) * MODEL_SCALE,
        at + Vec3::X * 4000.0 * MODEL_SCALE,
    ];
    let prey = before((at, angle), others.into_iter()).expect("one before it");
    assert!(prey.distance(Vec3::new(400.0, 0.0, 3000.0)) < 1.0, "{prey}");
    assert!(before((at, angle), others[..2].iter().copied()).is_none());

    let (_, bones) = wyrm();
    let mut walker = Walker::new(0.0);
    (walker.wyrm.held, walker.wyrm.prey) = (1.0, prey);
    let ends = wound(&bones, &lying(&bones, &walker), &walker.wyrm).ends(&bones);
    let middle = ends[..11].iter().sum::<Vec3>() / 11.0;
    assert!(middle.with_y(0.0).distance(prey) < 150.0, "{middle}");
}

#[test]
fn it_lies_over_cells_before_and_behind_it() {
    assert_eq!(along([5, 5], 0.0), [[5, 5], [5, 7], [5, 3]]);
    let east = std::f32::consts::FRAC_PI_2;
    assert_eq!(along([5, 5], east), [[5, 5], [7, 5], [3, 5]]);
}
