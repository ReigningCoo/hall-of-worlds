use shared::body::{BLEND_WHOLE, Layout, Side};
use shared::creature::CreatureKind;
use shared::sheet::DragonForm;

use super::*;
use crate::common::rig::WingBone;

fn form(form: DragonForm) -> Layout {
    Layout::in_form(CreatureKind::Dragon, Some(form)).unwrap()
}

#[test]
fn each_pair_has_an_arm_a_fold_and_four_fingers_on_both_sides() {
    for (shape, pairs) in [
        (DragonForm::Winged, 1),
        (DragonForm::FourWinged, 2),
        (DragonForm::Wingless, 0),
    ] {
        let joints = wing_joints(&form(shape));
        assert_eq!(joints.len(), pairs * 2 * 7, "{shape:?}");
        for pair in 0..pairs {
            let fingers = joints
                .iter()
                .filter(|joint| joint.pair == pair && matches!(joint.bone, WingBone::Finger(_)));
            assert_eq!(fingers.count(), 8);
        }
    }
}

#[test]
fn folded_wings_lie_over_the_ground_and_are_the_same_on_both_sides() {
    for shape in [DragonForm::Winged, DragonForm::FourWinged] {
        let wings = build(&form(shape), &Colours::PLAIN);
        assert_eq!(wings.shares.len(), wings.triangles.len());
        assert_eq!(wings.colours.len(), wings.triangles.len());
        let corners = || wings.corners();
        assert!(corners().all(|at| at.is_finite() && at.y > 200.0));
        let most = |side: Side| {
            let out = corners().map(|at| at.x * side.sign() as f32);
            out.fold(f32::MIN, f32::max)
        };
        assert!((most(Side::Left) - most(Side::Right)).abs() < 1.0);
    }
}

#[test]
fn wings_grow_as_a_body_without_any_changes_into_a_dragon() {
    let human = Layout::at_size(CreatureKind::Human).unwrap();
    let dragon = form(DragonForm::Winged);
    let reach = |t: i32| {
        let half = Layout::blend(&human, &dragon, t);
        let wings = build(&half, &Colours::PLAIN);
        wings.corners().map(|at| at.length()).fold(0.0, f32::max)
    };
    assert!(reach(BLEND_WHOLE * 3 / 4) < reach(BLEND_WHOLE));
}
