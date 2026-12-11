use super::*;

const FAR: DrawOrigin = DrawOrigin {
    x: 212_555,
    y: 22_358,
};

#[test]
fn cells_are_drawn_from_the_origin() {
    assert_eq!(cell_centre(FAR, 212_555, 22_358), Vec3::ZERO);
    assert_eq!(
        cell_centre(FAR, 212_556, 22_357),
        Vec3::new(CELL_SIZE, 0.0, -CELL_SIZE)
    );
}

#[test]
fn a_drawn_place_is_in_its_cell() {
    let middle = cell_centre(FAR, 212_600, 22_300);
    assert_eq!(cell_of(FAR, middle), (212_600, 22_300));
    let edge = middle + Vec3::new(0.49, 5.0, -0.49) * CELL_SIZE;
    assert_eq!(cell_of(FAR, edge), (212_600, 22_300));
    assert_eq!(drawn_cells(middle), Vec2::new(45.0, -58.0));
    let spot = Spot::new(212_600 * 240 + 30, 22_300 * 240 - 7);
    let drawn = FAR.units((spot.x, spot.y)) * CELL_SIZE;
    let point = Vec3::new(drawn.x, 1.0, drawn.y);
    assert_eq!(spot_of(FAR, point), spot);
}
