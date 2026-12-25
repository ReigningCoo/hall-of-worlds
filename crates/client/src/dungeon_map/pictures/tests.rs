use super::super::mesh::Built;
use super::*;

/// A remembered town's walls, roofs and roads, and furniture, are solid
/// wherever they are; a room's floor and walls only where all memory is.
#[test]
fn towns_and_furniture_are_remembered_solid() {
    let opaque = (1.0, AlphaMode::Opaque);
    for built in Built::ALL {
        assert_eq!(memory_look(Surface::Built(built), false), opaque);
    }
    for surface in [Surface::Town, Surface::Furniture] {
        assert_eq!(memory_look(surface, false), opaque);
    }
    for surface in [Surface::Floor, Surface::Wall, Surface::Timber] {
        let faint = (MEMORY_ALPHA, AlphaMode::Blend);
        assert_eq!(memory_look(surface, false), faint);
        assert_eq!(memory_look(surface, true), opaque);
    }
}

/// A sail fades by its corners' own opacity, solid or not.
#[test]
fn a_remembered_sail_still_fades() {
    for solid in [false, true] {
        let look = memory_look(Surface::TownBlend, solid);
        assert_eq!(look, (1.0, AlphaMode::Blend));
    }
}
