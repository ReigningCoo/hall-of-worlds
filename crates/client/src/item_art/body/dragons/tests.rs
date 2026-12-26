use std::collections::BTreeMap;

use bevy::prelude::*;
use shared::creature::CreatureKind;
use shared::sheet::{Appearance, Trait};

use super::super::reptiles;
use super::*;

/// Every kind of dragon.
const DRAGONS: [CreatureKind; 1] = [CreatureKind::Drake];
/// The most triangles one may have, its details too.
const MOST: usize = 12_000;

fn drawn(kind: CreatureKind, coat: u8) -> (Shaped, Shaped) {
    let layout = Layout::at_size(kind).unwrap();
    let looks = Appearance(BTreeMap::from([(Trait::CoatColour, coat)]));
    let worn = Colours::of(kind, &looks);
    let body = reptiles::build(&layout);
    let mut on = Shaped::default();
    reptiles::details(&mut on, &layout, &worn, &body.triangles);
    (body, on)
}

#[test]
fn a_colour_changes_only_the_colours() {
    for kind in DRAGONS {
        let (body, on) = drawn(kind, 0);
        for coat in 1..Trait::CoatColour.choices_for(kind).len() as u8 {
            let (other, other_on) = drawn(kind, coat);
            assert_eq!(body.triangles, other.triangles, "{kind:?} {coat}");
            assert_eq!(on.triangles, other_on.triangles, "{kind:?} {coat}");
            assert_ne!(on.colours, other_on.colours, "{kind:?} {coat}");
        }
    }
}

#[test]
fn they_are_not_too_many_triangles() {
    for kind in DRAGONS {
        let (body, on) = drawn(kind, 0);
        let count = body.triangles.len() + on.triangles.len();
        assert!(count <= MOST, "{kind:?}: {count}");
        assert_eq!(on.triangles.len(), on.colours.len(), "{kind:?}");
    }
}

#[test]
fn the_crest_stands_up_along_the_whole_of_them() {
    for kind in DRAGONS {
        let layout = Layout::at_size(kind).unwrap();
        let skin = Skin::whole(&layout);
        let line = ridge::along(&layout, &skin);
        for on in [ridge::On::Neck, ridge::On::Back, ridge::On::Tail] {
            assert!(line.iter().filter(|place| place.on == on).count() > 3);
        }
        assert!(line.iter().all(|place| place.up.y > 0.0), "{kind:?}");
        let tall = layout.parts.crest as f32;
        let out = |corners: &[Vec3; 3]| {
            corners
                .map(|at| skin.outside(at))
                .into_iter()
                .fold(0.0, f32::max)
        };
        for spine in crest::build(&line, tall) {
            assert!(out(&spine) > tall * 0.1, "{kind:?}: {spine:?}");
        }
    }
}
