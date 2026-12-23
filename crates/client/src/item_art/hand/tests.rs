use bevy::prelude::*;
use shared::armour::hands::Hand;
use shared::body::{Layout, Role};
use shared::creature::CreatureKind;

use super::*;

const GRIPS: [Grip; 4] = [Grip::Flat, Grip::Relaxed, Grip::Closed, Grip::Upright];

/// Every people's hands in every grip.
fn hands() -> impl Iterator<Item = (CreatureKind, Hand, Grip)> {
    CreatureKind::ALL.into_iter().flat_map(|kind| {
        let layout = Layout::of(kind).map(|layout| layout.upper_body().unwrap_or(layout));
        let hands: Vec<Hand> = (layout.iter())
            .flat_map(|layout| {
                let arms = layout.limbs().filter(|limb| limb.role == Role::Arm);
                arms.filter_map(|arm| Hand::of_arm(layout, arm))
            })
            .collect();
        (hands.into_iter()).flat_map(move |hand| GRIPS.map(|grip| (kind, hand, grip)))
    })
}

#[test]
fn a_people_has_the_fingers_its_kind_has() {
    for kind in CreatureKind::ALL {
        let Some(layout) = Layout::of(kind) else {
            continue;
        };
        let layout = layout.upper_body().unwrap_or(layout);
        let fingers = kind.def().fingers();
        if fingers.is_some()
            && layout
                .limbs()
                .any(|limb| Hand::of_arm(&layout, limb).is_some())
        {
            assert_eq!(Some(layout.parts.digits * 2), fingers, "{kind:?}");
        }
    }
}

#[test]
fn a_closed_finger_goes_round_what_it_holds_and_stays_as_long() {
    for (kind, hand, grip) in hands() {
        let flat = Shape::of(&hand, &Axes::of(&hand), Grip::Flat);
        let axes = Axes::gripping(&hand, grip);
        let shape = Shape::of(&hand, &axes, grip);
        assert_eq!(shape.fingers.len(), usize::from(hand.fingers), "{kind:?}");
        for (finger, straight) in shape.fingers.iter().zip(&flat.fingers) {
            let share = finger.length() / straight.length();
            assert!((0.7..1.2).contains(&share), "{kind:?} {grip:?}: {share}");
        }
        if matches!(grip, Grip::Closed | Grip::Upright) {
            let held = shape.held_at(&axes);
            for joint in shape.fingers.iter().flat_map(|digit| &digit.0) {
                let off = *joint - held;
                let round = (off - axes.forward * off.dot(axes.forward)).length();
                assert!(round > shape.finger, "{kind:?} {grip:?}: {round}");
            }
        }
    }
}

#[test]
fn knuckles_face_out_all_along_a_curled_finger() {
    for (kind, hand, grip) in hands() {
        let axes = Axes::gripping(&hand, grip);
        let shape = Shape::of(&hand, &axes, grip);
        for finger in &shape.fingers {
            let (_, along) = finger.at(1.0);
            let (out, forward) = across(along, &axes);
            assert!(out.dot(axes.out) > 0.5, "{kind:?} {grip:?}");
            assert!(forward.dot(axes.forward) > 0.9, "{kind:?} {grip:?}");
            assert!(out.dot(along).abs() < 0.01 && Vec3::is_finite(out));
        }
    }
}
