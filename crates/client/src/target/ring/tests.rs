use super::{LEAST_LINE, MOST_LINE, Ring};

#[test]
fn a_ring_fits_its_creatures_circle_whatever_its_size() {
    for radius in [2.0, 8.0, 24.0] {
        let ring = Ring::round(radius);
        assert!((ring.outer + ring.edge - radius).abs() < 1e-3, "{radius}");
        assert!(ring.tick_end > 0.0, "open in the middle, for the feet");
        assert!(ring.edge > 0.0, "white shows round the black");
    }
}

#[test]
fn its_line_is_never_a_hair_or_a_slab() {
    assert_eq!(Ring::round(2.0).line, LEAST_LINE);
    assert_eq!(Ring::round(24.0).line, MOST_LINE);
}
