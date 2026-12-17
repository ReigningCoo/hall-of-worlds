use super::*;
use shared::hall::GatePlace;

use crate::hall_view::GateModel;

#[test]
fn stone_coords_are_cells_across_and_up_the_frame() {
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
        assert!((position[0] / scale - coord[0]).abs() < 1e-5);
        assert!((position[1] / scale - coord[1]).abs() < 1e-5);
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
