use super::*;
use shared::hall::GatePlace;

use crate::hall_view::GateModel;

#[test]
fn stone_coords_are_cells_across_up_and_through_the_frame() {
    let design = GatePlace::from_number(0).design();
    let scale = 3.0;
    let mesh = stone_coords(GateModel::frame(design).mesh(scale), scale);
    let Some(VertexAttributeValues::Float32x3(positions)) =
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("positions");
    };
    let Some(VertexAttributeValues::Float32x2(coords)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)
    else {
        panic!("coordinates");
    };
    assert_eq!(positions.len(), coords.len());
    for (position, coord) in positions.iter().zip(coords) {
        let [x, y, z] = position.map(|p| p / scale);
        assert!((x + THROUGH.x * z - coord[0]).abs() < 1e-5);
        assert!((y + THROUGH.y * z - coord[1]).abs() < 1e-5);
    }
}

#[test]
fn reduce_motion_stills_the_veins() {
    let mut veins = Veined::default();
    assert!(!veins.still());
    veins.set_still(true);
    assert!(veins.still());
    veins.set_still(false);
    assert!(!veins.still());
}

#[test]
fn drifting_glints_never_jump_when_the_clock_wraps() {
    // Bevy's `globals.time` starts again every hour.
    for speed in DRIFT.to_array() {
        let cycles = f64::from(speed) * 3600.0;
        assert!((cycles - cycles.round()).abs() < 1e-3, "{cycles}");
    }
}
