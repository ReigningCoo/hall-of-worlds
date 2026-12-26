use super::super::trig::{cos, sin};
use super::super::{Frame, HUMAN, Joint};
use super::*;

/// Every kind's frame as it was worked out before layouts.
fn frame_before(kind: CreatureKind) -> Option<Frame> {
    match kind {
        CreatureKind::Human | CreatureKind::Beggar => Some(PERSON.frame()),
        CreatureKind::Giant => Some(GIANT),
        _ => Biped::of(kind).map(|biped| biped.proportions.frame()),
    }
}

#[test]
fn every_frame_is_the_same_seen_through_its_layout() {
    for kind in CreatureKind::ALL {
        assert_eq!(Frame::of(kind), frame_before(kind), "{kind:?}");
    }
    assert_eq!(Frame::of(CreatureKind::Human), Some(HUMAN));
}

#[test]
fn limbs_joints_are_the_frames_joints() {
    for kind in CreatureKind::ALL {
        let Some(layout) = Layout::of(kind) else {
            continue;
        };
        let Some(frame) = layout.frame() else {
            continue;
        };
        for side in Side::BOTH {
            let arm = layout
                .limb(Role::Arm, side)
                .or_else(|| layout.limb(Role::WingArm, side))
                .expect("arms");
            let expected = [
                Joint::Shoulder(side),
                Joint::Elbow(side),
                Joint::Wrist(side),
                Joint::Fingertips(side),
            ]
            .map(|joint| frame.joint(joint));
            let joints = layout.joints(arm);
            for (got, wanted) in joints.iter().zip(expected) {
                // Whole millimetres rounded along the way may differ by one.
                let off = (0..3).map(|i| (got[i] - wanted[i]).abs()).max();
                assert!(off <= Some(1), "{kind:?} {got:?} {wanted:?}");
            }
            let leg = layout.limb(Role::Leg, side).expect("legs");
            let joints = layout.joints(leg);
            let expected = [Joint::Hip(side), Joint::Knee(side), Joint::Ankle(side)]
                .map(|joint| frame.joint(joint));
            assert_eq!(joints[..3], expected, "{kind:?}");
            assert_eq!(joints[3][1], 0, "{kind:?}: the foot stands on the ground");
        }
    }
}

#[test]
fn bipeds_and_the_first_animals_have_layouts() {
    for kind in CreatureKind::ALL {
        let drawn =
            Frame::of(kind).is_some() || Beast::of(kind).is_some() || Taur::of(kind).is_some();
        assert_eq!(Layout::of(kind).is_some(), drawn, "{kind:?}");
    }
    assert!(Layout::of(CreatureKind::Horse).is_some());
    assert!(Layout::of(CreatureKind::Chicken).is_some());
    assert!(Layout::of(CreatureKind::Wolf).is_some());
    assert!(Layout::of(CreatureKind::Cattle).is_some());
    // Every animal drawn is a kind.
    for beast in super::super::BEASTS {
        let kind = CreatureKind::ALL
            .into_iter()
            .find(|kind| kind.def().name == beast.name);
        assert!(kind.is_some(), "{}", beast.name);
    }
    assert!(Layout::of(CreatureKind::Centaur).is_some());
}

#[test]
fn every_beast_stands_on_the_ground_without_a_frame() {
    for beast in super::super::BEASTS {
        let layout = beast.layout();
        assert_eq!(layout.frame(), None, "{}", beast.name);
        let mut legs = 0;
        for limb in layout.limbs() {
            let joints = layout.joints(limb);
            assert_eq!(
                joints.last().map(|joint| joint[1]),
                Some(0),
                "{}",
                beast.name
            );
            legs += 1;
        }
        use super::super::Plan;
        let wanted = match beast.plan {
            Plan::Fourfoot(_) => 4,
            Plan::Bird(_) => 2,
            Plan::Arthropod(body) => i32::from(body.pairs) * 2,
            Plan::Serpent(_)
            | Plan::Ooze(_)
            | Plan::Puddle(_)
            | Plan::Floating(_)
            | Plan::Fish(_) => 0,
        };
        assert_eq!(legs, wanted, "{}", beast.name);
        // The head is above the back (an insect's in front of its body, a
        // snake's low at the front of its coils, a bison's hung below its hump).
        let low = beast.name == "Bison";
        if !low
            && !matches!(
                beast.plan,
                Plan::Arthropod(_)
                    | Plan::Serpent(_)
                    | Plan::Ooze(_)
                    | Plan::Puddle(_)
                    | Plan::Floating(_)
                    | Plan::Fish(_)
            )
        {
            assert!(
                layout.chin()[1] > layout.spine.at(layout.spine.neck_base)[1],
                "{}",
                beast.name
            );
        }
    }
}

#[test]
fn a_spine_leans_forwards_as_it_tilts() {
    let mut spine = Layout::of(CreatureKind::Human).expect("people").spine;
    let [x, y, z] = spine.base;
    assert_eq!(spine.at(500), [x, y + 500, z]);
    spine.pitch = 90;
    assert_eq!(spine.at(500), [x, y, z + 500]);
    spine.pitch = 30;
    assert_eq!(spine.at(1000), [x, y + 866, z + 500]);
}

#[test]
fn sines_from_the_table() {
    assert_eq!(sin(0), 0);
    assert_eq!(sin(30), 5000);
    assert_eq!(sin(90), 10_000);
    assert_eq!(sin(150), 5000);
    assert_eq!(sin(-90), -10_000);
    assert_eq!(sin(390), 5000);
    assert_eq!(cos(0), 10_000);
    assert_eq!(cos(60), 5000);
    assert_eq!(cos(180), -10_000);
}

#[test]
fn a_centaur_wears_on_a_persons_frame_above_its_horse() {
    let layout = Layout::of(CreatureKind::Centaur).expect("a centaur");
    assert_eq!(layout.frame(), None);
    let (frame, offset) = layout.worn_frame().expect("an upper body");
    assert_eq!(frame, PERSON.frame());
    // Its hips stand on the horse's back, its head well above a person's.
    let hip = frame.hip + offset[1];
    assert!(hip > 1000, "{hip}");
    assert!(frame.height + offset[1] > 2000);
    let upper = layout.upper_body().expect("an upper body");
    assert_eq!(upper.limbs().count(), 2);
    assert!(upper.limbs().all(|limb| limb.role == Role::Arm));
    assert_eq!(upper.spine.base[1], hip);
}

#[test]
fn eight_legged_taurs_stand_on_eight_legs_and_wear_above() {
    for kind in [CreatureKind::Drider, CreatureKind::ScorpionMan] {
        let layout = Layout::of(kind).expect("a taur");
        let legs: Vec<_> = layout.limbs().collect();
        assert_eq!(legs.len(), 8, "{kind:?}");
        for leg in legs {
            assert_eq!(leg.role, Role::JointedLeg);
            let joints = layout.joints(leg);
            assert_eq!(joints.last().map(|joint| joint[1]), Some(0), "{kind:?}");
            // The knee rises above the body before the leg falls.
            assert!(joints[1][1] > joints[0][1], "{kind:?}");
        }
        let (frame, offset) = layout.worn_frame().expect("an upper body");
        assert!(frame.height + offset[1] > 2000, "{kind:?}");
        assert!(layout.parts.abdomen > 0);
    }
    assert!(Layout::of(CreatureKind::ScorpionMan).is_some_and(|layout| layout.parts.sting));
}

#[test]
fn an_upper_body_has_nothing_of_the_lower_ones_behind() {
    for kind in [
        CreatureKind::Centaur,
        CreatureKind::Drider,
        CreatureKind::ScorpionMan,
    ] {
        let parts = Layout::of(kind)
            .and_then(|layout| layout.upper_body())
            .expect("upper")
            .parts;
        assert_eq!(
            (parts.tail, parts.abdomen, parts.sting),
            (0, 0, false),
            "{kind:?}"
        );
    }
}

#[test]
fn a_giant_scorpion_has_pincers_and_a_tail_to_a_sting() {
    let parts = Layout::of(CreatureKind::GiantScorpion)
        .expect("a body")
        .parts;
    assert!(
        parts.sting && parts.tail > 0 && parts.pincers > 0,
        "{parts:?}"
    );
    let spider = Layout::of(CreatureKind::GiantSpider).expect("a body").parts;
    assert!(spider.fangs > 0 && spider.tail == 0, "{spider:?}");
}

#[test]
fn a_wyvern_walks_on_two_legs_and_its_wings() {
    let layout = Layout::of(CreatureKind::Wyvern).expect("a body");
    let parts = &layout.parts;
    assert!(
        parts.barb > 0 && !parts.sting && parts.wing > 0,
        "{parts:?}"
    );
    assert_eq!((parts.wings.fingered(), parts.wings.beside()), (1, 0));
    for role in [Role::Foreleg, Role::Hindleg] {
        let limbs: Vec<_> = layout.limbs().filter(|limb| limb.role == role).collect();
        assert_eq!(limbs.len(), 2);
        for limb in limbs {
            let end = layout.joints(limb).last().expect("bones")[1];
            assert!(end.abs() <= 1, "{role:?} {end}");
        }
    }
    // Its elbows stand behind its shoulders, and its wrists in front of them.
    let wing = layout.limbs().find(|limb| limb.role == Role::Foreleg);
    let joints = layout.joints(wing.expect("a wing"));
    assert!(joints[1][2] < joints[0][2] - 200 && joints[2][2] > joints[0][2]);
}

#[test]
fn a_giant_centipede_walks_on_seven_pairs_along_its_body() {
    let layout = Layout::of(CreatureKind::GiantCentipede).expect("a body");
    let legs: Vec<_> = layout
        .limbs()
        .filter(|limb| limb.role == Role::JointedLeg)
        .collect();
    assert_eq!(legs.len(), 14);
    for side in Side::BOTH {
        // Spread along the body, each pair further forwards than the last.
        let along: Vec<i32> = (legs.iter())
            .filter(|limb| limb.side == side)
            .map(|limb| match limb.girdle {
                Girdle::Along(along) => along,
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(along.len(), 7);
        assert!(along.windows(2).all(|pair| pair[0] < pair[1]), "{along:?}");
        assert!(
            along[6] - along[0] > layout.spine.neck_base / 2,
            "{along:?}"
        );
    }
    assert!(layout.parts.fangs > 0 && layout.parts.antennae > 0);
}

#[test]
fn a_giant_beetle_has_wing_cases_and_only_males_a_horn() {
    use super::super::{Coat, Horns};
    use crate::gender::Gender;
    let beetle = CreatureKind::GiantBeetle;
    let neutral = Layout::of(beetle).expect("a body").parts;
    assert_eq!(neutral.coat_shape, Coat::WingCases);
    assert!(neutral.coat_length > 0 && neutral.abdomen > 0);
    let male = Layout::of_gender(beetle, Gender::Male)
        .expect("a body")
        .parts;
    let female = Layout::of_gender(beetle, Gender::Female)
        .expect("a body")
        .parts;
    assert_eq!((male.horns, female.horns), (Horns::Beetle, Horns::None));
    assert!(male.horn_length > 0);
}
