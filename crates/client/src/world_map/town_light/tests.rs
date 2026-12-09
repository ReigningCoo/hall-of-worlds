use super::*;

#[test]
fn only_towns_have_a_light() {
    for kind in PoiKind::ALL {
        assert_eq!(reach_by_base(kind).is_some(), kind.is_town(), "{kind:?}");
    }
}

#[test]
fn every_glow_covers_its_base_and_a_city_three_towns() {
    let reach = [
        PoiKind::Hamlet,
        PoiKind::Village,
        PoiKind::Town,
        PoiKind::City,
    ]
    .map(|kind| reach_by_base(kind).unwrap());
    assert!(reach.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(reach[0] >= 1.0);
    assert_eq!(reach[3], 3.0 * reach[2]);
}

#[test]
fn every_glow_is_as_bright_at_its_edge() {
    // Illuminance at the edge: brightness over the distance squared.
    let at_edge = |reach: f32, height: f32| {
        let (intensity, range) = glow(reach, height);
        let to_edge = reach.hypot(height);
        assert_eq!(range, 2.0 * to_edge);
        intensity / (to_edge * to_edge)
    };
    let small = at_edge(10.0, 8.0);
    let large = at_edge(42.0, 31.5);
    assert!((small - large).abs() < small * 1e-4, "{small} {large}");
}
