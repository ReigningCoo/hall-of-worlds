use shared::creature::CreatureKind;

use super::*;
use crate::item_art::rig_for_tests;

fn after(seconds: f32, asleep: bool, share: &mut f32) -> Pose {
    let rig = rig_for_tests(CreatureKind::Dragon);
    let body = Body::of(&rig);
    let mut pose = Pose::rest(rig.joints.len());
    slumber(
        &mut pose,
        (&rig, &body),
        share,
        asleep,
        (seconds, 0.0, true),
    );
    pose
}

#[test]
fn it_sinks_to_the_ground_asleep_and_gets_up_again() {
    let mut share = 0.0;
    let half = after(TAKES / 2.0, true, &mut share);
    let down = after(TAKES, true, &mut share);
    assert!(down.lift.y < half.lift.y && half.lift.y < 0.0);
    assert_eq!(share, 1.0);
    let up = after(TAKES, false, &mut share);
    assert_eq!(up, Pose::rest(up.turns.len()));
}

#[test]
fn its_feet_come_to_the_ground_beside_it() {
    let rig = rig_for_tests(CreatureKind::Dragon);
    let body = Body::of(&rig);
    let pose = curled(&rig, &body);
    for leg in &body.legs {
        let hip = rig.joints[leg.joints[0]].from;
        let (mut turned, mut end) = (Quat::IDENTITY, hip + pose.lift);
        for &at in &leg.joints {
            turned *= pose.turns[at];
            end += turned * (rig.joints[at].to - rig.joints[at].from);
            assert!(end.y > -1.0, "under the ground: {end}");
        }
        let foot = rig.joints[*leg.joints.last().unwrap()].to.y;
        assert!((end.y - foot).abs() < 60.0, "{end}, {foot}");
    }
}

#[test]
fn its_head_rests_on_the_ground_and_not_in_it() {
    let rig = rig_for_tests(CreatureKind::Dragon);
    let body = Body::of(&rig);
    let pose = curled(&rig, &body);
    let (mut turned, mut end) = (Quat::IDENTITY, rig.joints[body.necks[0]].from + pose.lift);
    for &at in body.necks.iter().chain(&body.heads) {
        turned *= pose.turns[at];
        end += turned * (rig.joints[at].to - rig.joints[at].from);
        assert!((100.0..900.0).contains(&end.y), "{end}");
    }
    assert!(end.y < 320.0, "{end}");
}
