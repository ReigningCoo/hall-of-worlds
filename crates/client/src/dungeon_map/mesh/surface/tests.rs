use super::*;

/// Each surface's index is where it is in `ALL`, so meshes and materials kept
/// in that order line up.
#[test]
fn every_surface_is_at_its_index() {
    for (at, surface) in Surface::ALL.iter().enumerate() {
        assert_eq!(surface.index(), at, "{surface:?}");
    }
}
