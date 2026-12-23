use shared::creature::Size;

use super::{base_radius, ring_radius};

#[test]
fn a_tiny_creatures_ring_is_as_big_as_a_small_ones() {
    let ring = |size| ring_radius(base_radius(size));
    let small = base_radius(Size::Small);
    assert!(base_radius(Size::Tiny) < small);
    assert_eq!(ring(Size::Tiny), small);
    assert_eq!(ring(Size::Small), small);
    assert_eq!(ring(Size::Giant), base_radius(Size::Giant));
}
