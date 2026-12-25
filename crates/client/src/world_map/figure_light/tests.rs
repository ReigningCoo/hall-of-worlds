use super::*;

#[test]
fn figures_are_lit_with_the_ground() {
    let noon = fill(Vec3::ONE, 0.05, 0.0);
    let night = fill(Vec3::splat(0.02), 0.05, 0.0);
    assert!(noon.min_element() >= 0.5, "{noon}");
    assert!(night.max_element() < 0.05, "{night}");
    assert!(fill(Vec3::ZERO, 0.05, 1.0).min_element() > noon.max_element());
}

#[test]
fn materials_change_only_when_it_shows() {
    let now = Vec3::splat(0.5);
    assert!(!is_stale(now, now));
    assert!(!is_stale(now, now + TOLERANCE / 2.0));
    assert!(is_stale(now, now + TOLERANCE * 2.0));
    // Leaving the map clears even the last of it.
    assert!(is_stale(Vec3::splat(TOLERANCE / 2.0), Vec3::ZERO));
}
