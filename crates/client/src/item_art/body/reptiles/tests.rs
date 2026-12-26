use std::collections::BTreeMap;

use bevy::prelude::*;
use shared::body::Layout;
use shared::creature::CreatureKind;
use shared::sheet::{Appearance, Trait};

use super::super::marks;
use super::*;

const KINDS: [CreatureKind; 7] = [
    CreatureKind::Crocodile,
    CreatureKind::Dragon,
    CreatureKind::Drake,
    CreatureKind::GiantLizard,
    CreatureKind::Tortoise,
    CreatureKind::Wyrm,
    CreatureKind::Wyvern,
];

fn layout(kind: CreatureKind) -> Layout {
    Layout::at_size(kind).unwrap()
}

fn middle([a, b, c]: &Triangle) -> Vec3 {
    (*a + *b + *c) / 3.0
}

#[test]
fn their_skins_are_shaded_the_way_they_face_and_stay_above_the_ground() {
    for kind in KINDS {
        let layout = layout(kind);
        assert!(skin::is_reptile(&layout), "{kind:?}");
        let body = build(&layout);
        assert_eq!(body.triangles.len(), body.normals.len());
        let wrong = (body.triangles.iter().zip(&body.normals)).filter(|([a, b, c], normals)| {
            let out = (*b - *a).cross(*c - *a);
            out.dot(normals.iter().sum()) < 0.0
        });
        let wrong = wrong.count();
        assert!(wrong * 100 < body.triangles.len(), "{kind:?}: {wrong}");
        let lowest = (body.triangles.iter().flatten()).fold(f32::MAX, |low, at| low.min(at.y));
        assert!(lowest > -4.0, "{kind:?} {lowest}");
    }
}

#[test]
fn a_tail_goes_on_from_the_hips_to_its_measured_tip() {
    for kind in [CreatureKind::Crocodile, CreatureKind::GiantLizard] {
        let layout = layout(kind);
        let line = TailLine::of(&layout).unwrap();
        let mut before = f32::MAX;
        for share in 0..=20 {
            let oval = line.oval(share as f32 / 20.0);
            assert!(
                oval.across <= before && oval.at.y >= oval.up,
                "{kind:?} {share}"
            );
            before = oval.across;
        }
        let back = (build(&layout).triangles.iter().flatten()).fold(0.0_f32, |z, at| z.min(at.z));
        assert!((back - line.oval(1.0).at.z).abs() < 40.0, "{kind:?}");
    }
}

#[test]
fn a_crocodile_is_pale_underneath_and_not_on_its_back() {
    let layout = layout(CreatureKind::Crocodile);
    let pale = Appearance(BTreeMap::from([(Trait::Markings, 0)])).marks(CreatureKind::Crocodile);
    let (kept, marked) = marks::split(&layout, build(&layout), pale);
    let high = |of: &Shaped| {
        let all = of.triangles.iter().map(|face| middle(face).y);
        all.sum::<f32>() / of.triangles.len() as f32
    };
    assert!(marked.triangles.len() > 200);
    assert!(high(&marked) < high(&kept) * 0.75);
}

#[test]
fn a_shell_covers_the_trunk_and_is_alike_on_both_sides() {
    let layout = layout(CreatureKind::Tortoise);
    let colours = Colours::of(CreatureKind::Tortoise, &Appearance::default());
    let mut shell = Shaped::default();
    shell::build(&mut shell, &layout, &colours);
    let ends = (shell.triangles.iter().flatten())
        .fold([Vec3::MAX, Vec3::MIN], |[low, high], at| {
            [low.min(*at), high.max(*at)]
        });
    assert!((ends[0].x + ends[1].x).abs() < 1.0);
    let ring = layout.spine.rings.iter().map(|ring| ring.half).max();
    assert!(ends[1].x > ring.unwrap() as f32);
    // Seen from outside: every plate faces away from its middle.
    let inside = shell::room(&layout).0 - Vec3::Y * 10.0;
    let away = shell.triangles.iter().filter(|face| {
        let [a, b, c] = **face;
        (b - a).cross(c - a).dot(middle(face) - inside) > 0.0
    });
    assert!(away.count() * 100 > shell.triangles.len() * 85);
}
