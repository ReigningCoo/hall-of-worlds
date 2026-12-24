use shared::creature::CreatureKind;

use super::super::on_ground;
use super::*;

const FISH: [CreatureKind; 3] = [CreatureKind::Fish, CreatureKind::Eel, CreatureKind::Shark];

fn layout(kind: CreatureKind) -> Layout {
    Layout::at_size(kind).unwrap()
}

#[test]
fn the_head_carries_on_from_the_body_with_no_step() {
    for kind in FISH {
        let line = Line::of(&layout(kind));
        let mut before = line.kind.outline_at(0.0);
        // The nose itself is rounded off, so not the last of it.
        for at in 1..=190 {
            let along = at as f32 / 200.0;
            let now = line.kind.outline_at(along);
            for (a, b) in before.iter().zip(now) {
                assert!((a - b).abs() < 0.045, "{kind:?} at {along}: {a} {b}");
            }
            before = now;
        }
    }
}

#[test]
fn it_is_as_long_and_as_thick_as_its_layout() {
    for kind in FISH {
        let layout = layout(kind);
        let spine = &layout.spine;
        let (mut low, mut high) = (Vec3::MAX, Vec3::MIN);
        for at in build(&layout).corners() {
            (low, high) = (low.min(*at), high.max(*at));
        }
        let wide = spine.rings.iter().map(|ring| ring.half).max().unwrap() as f32;
        assert!((high.x - wide).abs() < wide * 0.03 + 1.0, "{kind:?}");
        assert!((low.z - spine.at(0)[2] as f32).abs() < 2.0, "{kind:?}");
        let head = (spine.neck_base + layout.head.length) as f32 + low.z;
        assert!(
            (high.z - head).abs() < head.abs() * 0.12,
            "{kind:?}: {high} {head}"
        );
    }
}

#[test]
fn its_fins_are_alike_on_both_sides_and_clear_of_the_ground() {
    for kind in FISH {
        let (layout, mut fins) = (layout(kind), Shaped::default());
        details(&mut fins, &layout, &Colours::PLAIN);
        assert_eq!(fins.triangles.len(), fins.colours.len());
        assert_eq!(fins.triangles.len(), fins.normals.len());
        let across = |way: f32| fins.corners().map(|at| at.x * way).fold(0.0, f32::max);
        assert!((across(1.0) - across(-1.0)).abs() < 0.01, "{kind:?}");
        // Out past its sides, and behind the stalk.
        let line = Line::of(&layout);
        assert!(across(1.0) > line.across, "{kind:?}");
        let rear = fins.corners().map(|at| at.z).fold(f32::MAX, f32::min);
        assert!(rear < line.axes.at(0.0).z - line.deep * 0.5, "{kind:?}");
        assert!(fins.corners().all(on_ground), "{kind:?}");
    }
}

#[test]
fn nothing_else_is_a_fish() {
    for kind in CreatureKind::ALL {
        if let Some(layout) = Layout::at_size(kind) {
            assert_eq!(is_fish(&layout), FISH.contains(&kind), "{kind:?}");
        }
    }
}
