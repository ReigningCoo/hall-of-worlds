//! What an animal's skin has in colours of its own.

use shared::creature::CreatureKind;

use super::super::animal;
use super::super::skin::tests::animals;
use super::*;

const COAT: [u8; 3] = [150, 110, 70];
const COLOURS: Colours = Colours {
    skin: COAT,
    ..Colours::PLAIN
};

/// An animal's details on its drawn skin.
fn drawn(layout: &Layout) -> Shaped {
    let skin = animal::build(layout).triangles;
    details(layout, &COLOURS, &skin, &Ends::default())
}

fn has_face(layout: &Layout) -> bool {
    layout.head.shape.is_some() && layout.head.length > 0
}

#[test]
fn every_animal_has_sound_details_with_a_colour_each() {
    for (name, layout) in animals() {
        let details = drawn(&layout);
        let count = details.triangles.len();
        assert_eq!(details.colours.len(), count, "{name}");
        assert_eq!(details.normals.len(), count, "{name}");
        assert!(details.corners().all(|at| at.is_finite()), "{name}");
        let normals = details.normals.iter().flatten();
        assert!(normals.clone().all(|out| out.is_normalized()), "{name}");
        // Few beside the skin's own.
        assert!(count < 1_200, "{name}: {count}");
        assert_eq!(details.painted().len(), count * 3, "{name}");
    }
}

/// Eyes, nose and mouth on the head's skin, neither under it nor off it: with nothing
/// on its skull or its feet, that is all there is.
#[test]
fn a_face_lies_on_the_skin() {
    for (name, mut layout) in animals() {
        if !has_face(&layout) {
            continue;
        }
        let parts = &mut layout.parts;
        (parts.ears, parts.antlers, parts.tusks) = (0, 0, 0);
        parts.horns = shared::body::Horns::None;
        parts.toes = shared::body::Toes::Pads;
        let skin = Skin::whole(&layout);
        let long = layout.head.length as f32;
        let face = drawn(&layout);
        assert!(face.triangles.len() > 50, "{name}");
        for at in face.corners() {
            let off = skin.outside(*at) / long;
            assert!((-0.12..0.12).contains(&off), "{name}: {off} at {at}");
        }
    }
}

#[test]
fn both_sides_of_a_face_are_the_same() {
    for (name, layout) in animals() {
        let details = drawn(&layout);
        let on = |side: f32| {
            (details.corners().filter(|at| at.x * side > 0.5)).fold(Vec3::ZERO, |sum, at| sum + *at)
        };
        let (left, right) = (on(1.0), on(-1.0));
        let apart = left.with_x(0.0).distance(right.with_x(0.0));
        assert!(apart < left.length() * 0.001 + 1.0, "{name}: {apart}");
    }
}

#[test]
fn eyes_are_in_front_of_the_ears_and_above_the_mouth() {
    let layout = Layout::of(CreatureKind::Wolf).expect("drawn");
    let shape = layout.head.shape.expect("measured");
    let skin = Skin::whole(&layout);
    let face = Face::of(&layout, &shape, &skin, &animal::build(&layout).triangles);
    let mut eyes = Shaped::default();
    eyes::build(&mut eyes, &face, COAT);
    let axes = HeadAxes::of(&layout, &shape);
    let skull = axes.local(axes.at(crown(&shape).along as f32, 0.0, 0.0)).0;
    for at in eyes.corners() {
        let (along, up, _) = axes.local(*at);
        assert!(along > skull, "{along} behind {skull}");
        assert!(up > axes.local(face.round(0.6, -30.0).at).1);
    }
}

#[test]
fn no_other_body_has_any() {
    for kind in [CreatureKind::Chicken, CreatureKind::Crocodile] {
        let layout = Layout::of(kind).expect("drawn");
        let details = details(&layout, &COLOURS, &[], &Ends::default());
        assert!(details.is_empty(), "{kind:?}");
    }
}
