//! Every four-legged animal's skin, and what is drawn from it.

use std::collections::HashMap;

use shared::creature::CreatureKind;
use shared::gender::Gender;
use shared::livestock::Stage;

use super::super::{animal, shank};
use super::*;

/// Every kind in scope, both sexes, grown and young.
fn animals() -> Vec<(String, Layout)> {
    let mut animals = Vec::new();
    for kind in CreatureKind::ALL {
        for gender in [Gender::Male, Gender::Female] {
            for stage in [Stage::Adult, Stage::Young] {
                let layout = Layout::of_stage(kind, gender, stage);
                if let Some(layout) = layout.filter(is_animal) {
                    animals.push((format!("{kind:?} {gender:?} {stage:?}"), layout));
                }
            }
        }
    }
    assert!(animals.len() > 60, "only {} animals", animals.len());
    animals
}

fn key(corner: Vec3) -> [i32; 3] {
    (corner * 16.0).round().as_ivec3().to_array()
}

/// Closed: as many faces run along each edge one way as the other.
#[test]
fn every_skin_is_one_closed_finite_surface() {
    for (name, layout) in animals() {
        let skin = build(&layout);
        let mut edges: HashMap<([i32; 3], [i32; 3]), i32> = HashMap::new();
        for face in &skin.triangles {
            let corners = face.map(key);
            for (from, to) in [(0, 1), (1, 2), (2, 0)] {
                let (a, b) = (corners[from], corners[to]);
                if a == b {
                    continue;
                }
                *edges.entry((a.min(b), a.max(b))).or_default() += if a < b { 1 } else { -1 };
            }
        }
        assert!(skin.corners().all(|corner| corner.is_finite()), "{name}");
        let open = edges.values().filter(|sum| **sum != 0).count();
        assert_eq!(open, 0, "{name}: {open} open edges of {}", edges.len());
    }
}

#[test]
fn every_corner_is_shaded_out_of_its_face() {
    for (name, layout) in animals() {
        let skin = build(&layout);
        assert_eq!(skin.normals.len(), skin.triangles.len());
        let mut wrong = 0;
        for ([a, b, c], normals) in skin.triangles.iter().zip(&skin.normals) {
            let face = (*b - *a).cross(*c - *a).normalize_or_zero();
            for normal in normals {
                assert!((normal.length() - 1.0).abs() < 0.01, "{name}: {normal}");
                wrong += usize::from(face.dot(*normal) < -0.2);
            }
        }
        assert!(
            wrong * 100 < skin.triangles.len() * 3,
            "{name}: {wrong} turned in"
        );
    }
}

#[test]
fn every_animal_stands_on_the_ground_and_not_below_it() {
    for (name, layout) in animals() {
        let whole = animal::build(&layout);
        let lowest = whole
            .corners()
            .map(|corner| corner.y)
            .fold(f32::MAX, f32::min);
        let tall = whole.corners().map(|corner| corner.y).fold(0.0, f32::max);
        assert!(lowest.abs() < tall * 0.03, "{name}: {lowest} of {tall}");
        let skin = build(&layout);
        assert!(skin.corners().all(|corner| corner.y > 0.0), "{name}");
    }
}

/// Shanks begin and tubes end inside the skin: no sawn-off end of a leg shows.
#[test]
fn no_leg_begins_outside_the_skin() {
    for (name, layout) in animals() {
        let blend = solids(&layout);
        for leg in layout.limbs().filter(|limb| shank::has_shank(limb)) {
            for corner in shank::first_ring(&layout, leg) {
                let outside = blend.outside(corner);
                assert!(outside < 0.0, "{name}: {outside} mm outside at {corner}");
            }
        }
    }
}

/// About three times what the tubes before it took (4,900 at most).
#[test]
fn no_animal_takes_too_many_triangles() {
    for (name, layout) in animals() {
        let count = animal::build(&layout).triangles.len();
        assert!((3_000..15_000).contains(&count), "{name}: {count}");
    }
}

#[test]
fn only_animals_on_four_legs_and_taurs_have_a_skin() {
    let has = |kind| is_animal(&Layout::of(kind).expect("drawn"));
    for kind in [
        CreatureKind::Human,
        CreatureKind::Chicken,
        CreatureKind::Crocodile,
    ] {
        assert!(!has(kind), "{kind:?}");
    }
    for kind in [CreatureKind::Pig, CreatureKind::Horse, CreatureKind::Wolf] {
        assert!(has(kind), "{kind:?}");
    }
    for kind in CreatureKind::ALL {
        let Some(layout) = Layout::of(kind) else {
            continue;
        };
        let forelegs = layout.limbs().any(|limb| limb.role == Role::Foreleg);
        assert_eq!(
            is_animal(&layout),
            forelegs && !layout.parts.sprawl,
            "{kind:?}"
        );
    }
}

/// A strap goes round the outside of an animal: a pet's collar can be seen on it.
#[test]
fn tack_goes_over_the_skin_not_through_it() {
    use shared::material::Material;
    use shared::tack::{Tack, TackForm};
    for kind in [CreatureKind::Horse, CreatureKind::Wolf, CreatureKind::Bear] {
        let layout = Layout::at_size(kind).expect("a body");
        let skin = solids(&layout);
        for tack in [Tack::Collar, Tack::Belt, Tack::Saddle] {
            let leather = Material::Leather;
            let triangles = super::super::tack_on(&layout, &TackForm { tack, leather });
            let far = layout.spine.rings.iter().map(|ring| ring.half).max();
            for corner in triangles.iter().flatten() {
                let out = skin.outside(*corner);
                assert!(
                    out < far.unwrap_or(0) as f32,
                    "{kind:?} {tack:?}: {out} off"
                );
            }
            // The first strap's sides, before anything hanging from it.
            let strap = &triangles[..super::super::ROUND * 3 * 2];
            for corner in strap.iter().flatten() {
                let out = skin.outside(*corner);
                assert!(out > 1.0, "{kind:?} {tack:?}: {out} at {corner}");
            }
        }
    }
}
