use std::collections::BTreeMap;

use shared::body::Layout;
use shared::creature::CreatureKind;
use shared::sheet::{Appearance, Trait};

use super::super::{Shaped, build};
use super::*;

fn marks(kind: CreatureKind, choice: u8) -> Marks {
    Appearance(BTreeMap::from([(Trait::Markings, choice)]))
        .marks(kind)
        .unwrap()
}

/// The middles of the marked triangles.
fn marked(kind: CreatureKind, choice: u8) -> (Layout, Vec<Vec3>) {
    let layout = Layout::at_size(kind).unwrap();
    let (_, marked) = split(&layout, build(&layout), Some(marks(kind, choice)));
    let middles = marked
        .triangles
        .iter()
        .map(|[a, b, c]| (*a + *b + *c) / 3.0)
        .collect();
    (layout, middles)
}

#[test]
fn a_wolf_is_pale_underneath_and_on_its_face_not_on_its_back() {
    let (layout, middles) = marked(CreatureKind::Wolf, 0);
    assert!(!middles.is_empty());
    let bones = Bones::of(&layout);
    let on = |part: u32| -> Vec<Vec3> {
        middles
            .iter()
            .copied()
            .filter(|at| bones.part_at(*at) == part)
            .collect()
    };
    // The trunk's markings are all on its lower half, none on its back.
    assert!(on(BodyPart::TRUNK).len() > 10);
    assert!(
        on(BodyPart::TRUNK)
            .iter()
            .all(|at| trunk::underside(&layout, *at) > 0.0)
    );
    assert!(on(BodyPart::HEAD).len() > 5);
}

#[test]
fn no_markings_leave_the_skin_as_it_was() {
    let layout = Layout::at_size(CreatureKind::Wolf).unwrap();
    let skin = build(&layout);
    let (kept, marked) = split(&layout, skin.clone(), None);
    assert_eq!(kept, skin);
    assert!(marked.is_empty());
}

#[test]
fn cattle_patches_differ_by_their_layout() {
    let (_, first) = marked(CreatureKind::Cattle, 2);
    let (_, second) = marked(CreatureKind::Cattle, 3);
    assert!(first.len() > 20 && second.len() > 20);
    assert_ne!(first, second);
}

/// How much of the body these cover.
fn area(shaped: &Shaped) -> f32 {
    (shaped.triangles.iter())
        .map(|[a, b, c]| (*b - *a).cross(*c - *a).length())
        .sum()
}

#[test]
fn every_marking_marks_something_and_leaves_some_coat() {
    for kind in CreatureKind::ALL {
        for choice in 0..Trait::Markings.choices_for(kind).len() as u8 {
            let Some(marks) = Appearance(BTreeMap::from([(Trait::Markings, choice)])).marks(kind)
            else {
                continue;
            };
            // A tortoise's are on its shell (`reptiles/shell.rs`).
            if kind == CreatureKind::Tortoise {
                continue;
            }
            let layout = Layout::at_size(kind).unwrap();
            let (kept, marked) = split(&layout, build(&layout), Some(marks));
            assert!(!marked.is_empty(), "{kind:?} {choice}");
            // By area, as an animal's triangles are smaller at a marking's edge.
            let share = area(&kept) / (area(&kept) + area(&marked));
            assert!(share > 0.35, "{kind:?} {choice}: {share} left");
        }
    }
}

#[test]
fn a_brindle_is_striped_on_trunk_and_legs_never_the_head() {
    let layout = Layout::at_size(CreatureKind::Coo).unwrap();
    let coat = Appearance(BTreeMap::from([(Trait::CoatColour, 4)]));
    let marks = coat.marks(CreatureKind::Coo).unwrap();
    let (kept, marked) = split(&layout, build(&layout), Some(marks));
    let bones = Bones::of(&layout);
    let striped = area(&marked) / (area(&kept) + area(&marked));
    let parts: Vec<u32> = (marked.triangles)
        .iter()
        .map(|[a, b, c]| bones.part_at((*a + *b + *c) / 3.0))
        .collect();
    let on = |part: u32| parts.iter().filter(|&&at| at == part).count();
    assert!(on(BodyPart::TRUNK) > 20);
    assert!(
        parts.iter().any(|&part| part > BodyPart::HEAD),
        "on the legs"
    );
    // But for a sliver of a stripe ending where the neck does.
    assert!(on(BodyPart::HEAD) <= 3);
    // Stripes, not a second coat: well under half is striped.
    assert!(striped < 0.4, "{striped}");
}

/// Cutting an animal's skin along its markings leaves it the same surface: as many edges
/// one way as the other, so no gap opens where two triangles meet.
#[test]
fn an_animals_markings_leave_its_skin_whole() {
    for kind in [
        CreatureKind::Wolf,
        CreatureKind::Leopard,
        CreatureKind::Hyena,
        CreatureKind::Bison,
    ] {
        left_whole(kind);
    }
}

fn left_whole(kind: CreatureKind) {
    let layout = Layout::at_size(kind).unwrap();
    let skin = super::super::skin::build(&layout);
    let before = area(&skin);
    let (kept, marked) = split(&layout, skin, Some(marks(kind, 0)));
    assert!((area(&kept) + area(&marked) - before).abs() < before * 0.001);
    let key = |at: Vec3| (at * 16.0).round().as_ivec3().to_array();
    let mut edges: BTreeMap<([i32; 3], [i32; 3]), i32> = BTreeMap::new();
    for face in kept.triangles.iter().chain(&marked.triangles) {
        let corners = face.map(key);
        for (from, to) in [(0, 1), (1, 2), (2, 0)] {
            let (a, b) = (corners[from], corners[to]);
            *edges.entry((a.min(b), a.max(b))).or_default() += (a < b) as i32 - (b < a) as i32;
        }
    }
    let open = edges.values().filter(|sum| **sum != 0).count();
    assert_eq!(open, 0, "{kind:?}, of {}", edges.len());
}

#[test]
fn a_leopard_has_many_small_spots_and_none_on_its_head() {
    let (layout, middles) = marked(CreatureKind::Leopard, 0);
    let bones = Bones::of(&layout);
    // Each about six triangles.
    assert!(middles.len() > 600, "{}", middles.len());
    let on_head = |at: &&Vec3| bones.part_at(**at) == BodyPart::HEAD;
    assert!(middles.iter().filter(on_head).count() < middles.len() / 50);
}
