use std::collections::HashMap;

use shared::body::{Feet, Layout};
use shared::creature::CreatureKind;
use shared::gender::Gender;
use shared::sheet::Appearance;

use super::*;
use crate::item_art::colours::Colours;
use crate::item_art::face_shape::{COLUMNS, FaceCover, FaceShape, ROWS, front};

/// Every people's layout of each sex, a taur's upper body's as its own.
fn peoples() -> impl Iterator<Item = (CreatureKind, Layout)> {
    const SEXES: [Gender; 3] = [Gender::Neutral, Gender::Male, Gender::Female];
    (CreatureKind::ALL.into_iter())
        .flat_map(|kind| SEXES.map(|sex| (kind, sex)))
        .filter_map(|(kind, sex)| {
            let layout = Layout::of_gender(kind, sex)?;
            Some((kind, layout.upper_body().unwrap_or(layout)))
        })
        .filter(|(_, layout)| skin::is_person(layout))
}

#[test]
fn everyone_who_wears_things_has_a_persons_skin() {
    for kind in CreatureKind::ALL {
        let Some(layout) = Layout::of(kind) else {
            continue;
        };
        let upper = layout.upper_body().unwrap_or(layout);
        let wears = layout.worn_frame().is_some();
        assert_eq!(wears, skin::is_person(&upper), "{kind:?}");
    }
}

#[test]
fn the_skin_is_one_surface_open_only_inside_talons() {
    for (kind, layout) in peoples() {
        let (rest, arms) = one_skin(&layout, Ends::default());
        let mut sides: HashMap<[[u32; 3]; 2], i32> = HashMap::new();
        let faces = rest.triangles.iter().chain(&arms.triangles);
        for face in faces {
            // -0 and 0 are one place.
            let at = face.map(|at| (at + Vec3::ZERO).to_array().map(f32::to_bits));
            for (from, to) in [(0, 1), (1, 2), (2, 0)] {
                *sides.entry([at[from], at[to]]).or_default() += 1;
                *sides.entry([at[to], at[from]]).or_default() -= 1;
            }
        }
        // Each side of a triangle is another's too, the other way round.
        let open = sides.values().filter(|count| **count > 0).count();
        let closed = matches!(
            layout.parts.feet,
            Feet::Plantigrade | Feet::Digitigrade | Feet::Hooves
        );
        let legs = (going_on(&layout)).filter(|limb| limb.role == Role::Leg && !closed);
        let open_arms = going_on(&layout).filter(|limb| limb.role != Role::Leg);
        let open_arms =
            open_arms.filter(|arm| BareHand::of(&layout, arm, Ends::default()).is_none());
        let limbs = legs.count() + open_arms.count();
        assert_eq!(open, limbs * oval::POINTS, "{kind:?}");
    }
}

#[test]
fn the_skin_faces_out_as_it_is_shaded() {
    for (kind, layout) in peoples() {
        let (rest, arms) = one_skin(&layout, Ends::default());
        for skin in [rest, arms] {
            let wrong = (skin.triangles.iter().zip(&skin.normals))
                .filter(|([a, b, c], shaded)| {
                    let out = (*b - *a).cross(*c - *a);
                    out.length() > 20.0 && out.dot(shaded.iter().sum()) < 0.0
                })
                .count();
            assert!(wrong * 200 < skin.triangles.len(), "{kind:?}: {wrong}");
        }
    }
}

#[test]
fn a_people_takes_no_more_than_three_times_the_triangles_it_did() {
    for (kind, layout) in peoples() {
        // The fewest any took faceted, without hair, was 2208.
        let triangles = build(&layout).triangles.len();
        assert!(triangles < 2208 * 3, "{kind:?}: {triangles}");
    }
}

#[test]
fn the_skin_stays_inside_the_outline_worn_things_are_made_to_fit() {
    for (kind, layout) in peoples() {
        let (rest, _) = one_skin(&layout, Ends::default());
        // The neck flows into the head from where the skin is cut across it.
        let (root, chin) = (
            super::super::trunk::neck_root(&layout),
            super::super::point(layout.chin()),
        );
        let top = match head::shape(&layout) {
            Some(_) => root.y + (chin.y - root.y) * 0.4,
            None => f32::MAX,
        };
        // A tail goes on out of it from where it is cut across that.
        let tail = skin::person_tail(&layout);
        let on_the_tail =
            |at: &Vec3| (tail.as_ref()).is_some_and(|tail| (*at - tail.cut).dot(tail.along) > -1.0);
        let below_the_head = (rest.corners()).filter(|at| at.y < top && !on_the_tail(at));
        let (furthest, at) = skin::furthest_out(&layout, below_the_head);
        // A little in the creases of the armpits, the fork and under the neck, where the
        // triangles span them; what people wear is loose there.
        let most = if at.y > layout.spine.base[1] as f32 {
            6.0
        } else if at.x.abs() < 40.0 {
            2.5
        } else {
            0.5
        };
        assert!(furthest < most, "{kind:?}: {furthest} mm out at {at}");
    }
}

/// Every people's head that is a person's.
fn heads() -> impl Iterator<Item = (CreatureKind, Layout, FaceShape)> {
    peoples().filter_map(|(kind, layout)| Some((kind, layout, head::shape(&layout)?)))
}

#[test]
fn a_head_is_inside_what_is_worn_on_it() {
    for (kind, _, shape) in heads() {
        for row in 0..ROWS {
            for column in 0..COLUMNS {
                let at = (shape.corner(row, column) - shape.middle) / shape.half;
                // A nose stands out in front, a goblin's furthest, and a brow, inside any helmet's
                // face (`people_dressed_tests.rs`).
                let out = at.length();
                let nose = column < 4 && (-0.6..0.0).contains(&at.y);
                let brow = column < 7 && (0.0..0.3).contains(&at.y);
                let most = if nose {
                    1.4
                } else if brow {
                    1.15
                } else {
                    1.05
                };
                // Upright below the middle, as helmets hang, and out to the face.
                let below = Vec3::new(at.x, 0.0, at.z).length();
                let out = if at.y < 0.0 { below } else { out };
                assert!(out < most, "{kind:?}: {row} {column} {out} {at}");
                if at.y < 0.0 && at.z > 0.0 && !nose {
                    // Under the chin nothing goes round it but the chin itself.
                    let room = front(at.y.max(-1.0));
                    assert!(at.z < room + 0.1, "{kind:?}: {row} {column} {at} {room}");
                }
            }
        }
    }
}

#[test]
fn what_is_laid_on_a_face_is_on_its_skin() {
    let (_, _, shape) = heads().next().expect("a head");
    for row in 1..ROWS {
        // Straight ahead rows are as far up as they say.
        let rise = shared::body::FACE_RISES[row] as f32;
        let on = shape.on(0.0, rise, 0.0);
        assert!(on.distance(shape.corner(row, 0)) < 0.1, "{row}: {on}");
    }
    let off = shape.on(25.0, 0.0, 3.0).distance(shape.on(25.0, 0.0, 0.0));
    assert!((off - 3.0).abs() < 0.01, "{off}");
    let [left, right] = [20.0, -20.0].map(|turn| shape.on(turn, -30.0, 1.0));
    assert_eq!(left, right.with_x(-right.x));
}

#[test]
fn ears_are_as_long_as_they_should_be_and_outside_the_head() {
    let tip = |kind| {
        let layout = Layout::of(kind).expect("a body");
        let ear = ear::Ear::of(&layout).expect("ears");
        let corners = ear.skin().into_iter().flatten();
        corners.map(|at| at.x).fold(0.0, f32::max) / layout.head.half.0 as f32
    };
    let [human, orc, elf] = [CreatureKind::Human, CreatureKind::Orc, CreatureKind::Elf].map(tip);
    assert!(human > 1.0 && human < 1.4, "{human}");
    assert!(human < orc && orc < elf, "{human} {orc} {elf}");
}

#[test]
fn feet_in_shoes_are_inside_them() {
    for (kind, layout) in peoples() {
        if layout.parts.feet != Feet::Plantigrade {
            continue;
        }
        for leg in going_on(&layout).filter(|limb| limb.role == Role::Leg) {
            let foot = foot::BareFoot::of(&layout, leg, Ends::default());
            let shape = foot.shape();
            for at in foot.rings(true).into_iter().flatten() {
                if at.y > shape.ankle * 0.8 {
                    continue; // Where the leg comes down into it.
                }
                let (wide, high, middle) = shape.section(at.z, 4.0);
                let x = (at.x - foot.ankle.x) / wide;
                let y = (at.y - middle) / high;
                assert!(x.hypot(y) < 1.02, "{kind:?}: {at} {x} {y}");
            }
        }
    }
}

#[test]
fn no_nose_is_out_of_a_closed_helmet() {
    for (kind, layout, shape) in heads() {
        let furthest = |shape: FaceShape| {
            let corners = (0..ROWS).map(|row| shape.corner(row, 0).z - shape.middle.z);
            corners.fold(0.0, f32::max) / shape.half.z
        };
        // An orc's is flat already.
        if kind == CreatureKind::Goblin {
            assert!(furthest(shape) > 1.2, "{kind:?} has a nose");
        }
        let masked = furthest(shape.behind(FaceCover::Helmet));
        assert!(masked < 1.05, "{kind:?} {:?}: {masked}", layout.parts.sex);
    }
}

#[test]
fn underwear_is_seen_on_every_skin() {
    for kind in CreatureKind::ALL {
        let skin = Colours::of(kind, &Appearance::default()).skin;
        let worn = underwear::colour_on(skin);
        let apart: u32 = (skin.iter().zip(worn))
            .map(|(a, b)| u32::from(a.abs_diff(b)))
            .sum();
        assert!(apart > 60, "{kind:?}: {skin:?} {worn:?}");
    }
}

#[test]
fn a_leg_bent_on_its_toes_is_straight_in_boots() {
    let layout = Layout::of(CreatureKind::Lizardfolk).unwrap();
    assert_eq!(Ends::default().standing(&layout), layout);
    let shod = Ends::in_boots().standing(&layout);
    assert_eq!(shod.parts.feet, Feet::Plantigrade);
}
