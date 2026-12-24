use std::collections::BTreeMap;

use shared::creature::CreatureKind;
use shared::sheet::{Appearance, Trait};

use super::super::marks as all_marks;
use super::*;

fn layout(kind: CreatureKind) -> Layout {
    Layout::at_size(kind).unwrap()
}

#[test]
fn a_snake_narrows_at_its_neck_and_lies_on_the_ground() {
    for kind in [CreatureKind::Viper, CreatureKind::Python] {
        let layout = layout(kind);
        assert!(is_snake(&layout), "{kind:?}");
        let ovals = ovals(&layout);
        let head = &ovals[ovals.len() - 9..];
        let neck = ovals[ovals.len() - 10].across;
        let widest = head.iter().map(|oval| oval.across).fold(0.0, f32::max);
        assert!(neck * 1.1 < widest, "{kind:?}: {neck} {widest}");
        // From the tail to the nose, never turning back.
        let on = ovals.windows(2).all(|pair| pair[1].at.z > pair[0].at.z);
        assert!(on, "{kind:?}");
        let low = (build(&layout).triangles.iter().flatten()).fold(f32::MAX, |y, at| y.min(at.y));
        assert!((-1.0..6.0).contains(&low), "{kind:?} {low}");
    }
}

#[test]
fn fish_are_no_snakes() {
    assert!(!is_snake(&layout(CreatureKind::Eel)));
}

#[test]
fn its_pattern_is_along_the_whole_back() {
    for kind in [CreatureKind::Viper, CreatureKind::Python] {
        let layout = layout(kind);
        let looks = Appearance(BTreeMap::from([(Trait::Markings, 0)]));
        let (kept, marked) = all_marks::split(&layout, build(&layout), looks.marks(kind));
        let long = layout.spine.neck_base as f32;
        for part in 0..5 {
            let from = -long / 2.0 + long * part as f32 / 5.0;
            let on = |of: &Shaped| {
                (of.triangles.iter())
                    .filter(|[a, ..]| (from..from + long / 5.0).contains(&a.z))
                    .count()
            };
            assert!(on(&kept) > 40 && on(&marked) > 40, "{kind:?} {part}");
        }
    }
}
