use shared::body::{FISH_HEAD, Fish, NONE, Parts};

use super::super::features::wings;

fn fish() -> shared::body::Layout {
    Fish {
        body: 380,
        girth: (40, 85),
        hover: 60,
        head: (110, 0, &FISH_HEAD),
    }
    .layout(Parts {
        fins: true,
        slither: true,
        ..NONE
    })
}

#[test]
fn a_fish_has_fins_on_its_back_sides_and_tail() {
    let layout = fish();
    let fins = wings(&layout);
    // Back fin, two side fins and three for the tail, each both faces.
    assert_eq!(fins.len(), (1 + 2 + 3) * 2);
    let points = fins.iter().flatten();
    let top = points.clone().map(|p| p.y).fold(f32::MIN, f32::max);
    let back_of_trunk = (layout.spine.base[1] + 85) as f32;
    assert!(top > back_of_trunk, "the back fin stands above the trunk");
    let rear = points.clone().map(|p| p.z).fold(f32::MAX, f32::min);
    assert!(
        rear < layout.spine.base[2] as f32,
        "the tail fin trails behind"
    );
    // Out of the sides.
    assert!(points.clone().any(|p| p.x > 40.0) && points.clone().any(|p| p.x < -40.0));
}

#[test]
fn nothing_else_has_fins() {
    let mut layout = fish();
    layout.parts.fins = false;
    assert!(wings(&layout).is_empty());
}
