//! Animals' legs below the skin, and their feet.

use shared::creature::CreatureKind;

use super::super::skin::tests::animals;
use super::*;

/// The left legs' shanks alone, with their feet's triangles.
fn legs(layout: &Layout) -> Vec<(Shank, Vec<Triangle>)> {
    (layout.limbs())
        .filter(|leg| leg.side == Side::Left && has_shank(leg))
        .map(|leg| {
            let shank = Shank::of(layout, leg);
            let mut foot = Vec::new();
            foot_of(&mut foot, layout, &shank);
            (shank, foot)
        })
        .collect()
}

#[test]
fn every_foot_stands_flat_on_the_ground_under_its_leg() {
    for (name, layout) in animals() {
        let legs = legs(&layout);
        assert_eq!(legs.len(), 2, "{name}");
        for (shank, foot) in legs {
            let corners = || foot.iter().flatten();
            let lowest = corners().map(|at| at.y).fold(f32::MAX, f32::min);
            assert!(lowest.abs() < 0.5, "{name}: {lowest}");
            let ground = shank.joints[3];
            let along = |at: &Vec3| at.z - ground.z;
            // Not its dewclaws, which are off the ground.
            let (back, front) = corners()
                .filter(|at| at.y < 0.5)
                .map(along)
                .fold((f32::MAX, f32::MIN), |(low, high), z| {
                    (low.min(z), high.max(z))
                });
            assert!(back < 0.0 && front > 0.0, "{name}: {back} to {front}");
            assert!(front - back < shank.foot * 1.6, "{name}: {back} to {front}");
        }
    }
}

/// How many separate parts of a foot touch the ground at its toes.
#[test]
fn hooves_are_cloven_or_single_by_animal() {
    for (kind, toes) in [
        (CreatureKind::Horse, Toes::One),
        (CreatureKind::Donkey, Toes::One),
        (CreatureKind::Mule, Toes::One),
        (CreatureKind::Centaur, Toes::One),
        (CreatureKind::Cattle, Toes::Two),
        (CreatureKind::Pig, Toes::Two),
        (CreatureKind::Deer, Toes::Two),
        (CreatureKind::Dromedary, Toes::Pads),
        (CreatureKind::Llama, Toes::Pads),
    ] {
        let layout = Layout::of(kind).expect("drawn");
        assert_eq!(layout.parts.toes, toes, "{kind:?}");
        for (shank, foot) in legs(&layout) {
            // Any of its faces crossing the middle of its foot, in front?
            let middle = shank.joints[3];
            let crossed = foot.iter().any(|face| {
                let across = face.map(|at| at.x - middle.x);
                let ahead = face.iter().all(|at| at.z > middle.z);
                ahead && across.iter().any(|x| *x > 1.0) && across.iter().any(|x| *x < -1.0)
            });
            if toes != Toes::Pads {
                assert_eq!(crossed, toes == Toes::One, "{kind:?}");
            }
        }
    }
}

#[test]
fn a_hoof_has_a_hard_edge_round_its_sole_and_a_paw_is_smooth() {
    // The sharpest turn between two ways out at one place on the ground.
    let sharpest = |kind| {
        let layout = Layout::of(kind).expect("drawn");
        let (_, foot) = legs(&layout).remove(0);
        let mut body = Shaped::default();
        body.add_smooth(foot);
        let ways: Vec<_> = (body.corners().zip(body.normals.iter().flatten())).collect();
        let mut least = 1.0_f32;
        for (at, out) in ways.iter().filter(|(at, _)| at.y < 0.5) {
            for (_, other) in ways.iter().filter(|(place, _)| place == at) {
                least = least.min(out.dot(**other));
            }
        }
        least
    };
    assert!(sharpest(CreatureKind::Horse) < 0.6);
    assert!(sharpest(CreatureKind::Cattle) < 0.6);
}

/// No ring shows where a leg leaves the skin: it lies on it there, or under wool.
#[test]
fn a_leg_never_stands_off_the_skin_where_it_leaves_it() {
    for (name, layout) in animals() {
        let skin = Skin::whole(&layout);
        for leg in layout.limbs().filter(|leg| has_shank(leg)) {
            let shank = Shank::of(&layout, leg);
            let rings = sections::of(&shank, None);
            let mut one = Shaped::default();
            ring::loft(&mut one, &rings[1..3], &skin);
            // The first ring of the two: every third corner of its faces' starts.
            for corner in one.corners().step_by(6) {
                let off = skin.outside(*corner);
                let thick = shank.thick[0];
                assert!(off < thick * 0.04, "{name}: {off} of {thick}");
            }
        }
    }
}

#[test]
fn a_hock_stands_out_behind_its_leg_and_a_knee_does_not() {
    let layout = Layout::of(CreatureKind::Horse).expect("drawn");
    for (shank, _) in legs(&layout) {
        let rings = sections::of(&shank, None);
        let joint = rings[3];
        let deeper = joint.back / joint.front;
        assert_eq!(deeper > 1.3, shank.hind, "{deeper}");
    }
}

/// The skin's cubes miss a rabbit's arms, so its legs have a core up through them.
#[test]
fn only_legs_too_slender_for_the_skin_have_a_core() {
    for (kind, cored) in [
        (CreatureKind::Rabbit, true),
        (CreatureKind::Hare, true),
        (CreatureKind::Horse, false),
        (CreatureKind::Pig, false),
    ] {
        let layout = Layout::of(kind).expect("drawn");
        let (_, cube) = Skin::whole(&layout).surface();
        let slender = legs(&layout)
            .iter()
            .any(|(shank, _)| shank.is_slender(cube));
        assert_eq!(slender, cored, "{kind:?}");
    }
}
