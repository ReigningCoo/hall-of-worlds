use std::collections::HashMap;

use shared::body::{Feet, Layout};
use shared::creature::CreatureKind;

use super::*;

/// Every people's layout, a taur's upper body's as its own.
fn peoples() -> impl Iterator<Item = (CreatureKind, Layout)> {
    (CreatureKind::ALL.into_iter())
        .filter_map(|kind| {
            let layout = Layout::of(kind)?;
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
        let (furthest, at) = skin::furthest_out(&layout, rest.corners());
        // A little in the creases of the armpits and under the neck, where the
        // triangles span them; what people wear is loose there.
        let most = if at.y > layout.spine.base[1] as f32 {
            6.0
        } else {
            0.5
        };
        assert!(furthest < most, "{kind:?}: {furthest} mm out at {at}");
    }
}

#[test]
fn feet_in_shoes_are_inside_them() {
    for (kind, layout) in peoples() {
        if layout.parts.feet != Feet::Plantigrade {
            continue;
        }
        for leg in going_on(&layout).filter(|limb| limb.role == Role::Leg) {
            let foot = foot::BareFoot::of(&layout, leg);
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
