use super::*;

/// Far out in the wilderness, as the owner's character was.
const FAR: DrawOrigin = DrawOrigin {
    x: 212_555,
    y: 22_358,
};

#[test]
fn the_origin_is_drawn_at_nought() {
    assert_eq!(FAR.cell(212_555, 22_358), Vec2::ZERO);
    assert_eq!(FAR.cell(212_557, 22_355), Vec2::new(2.0, -3.0));
    assert_eq!(DrawOrigin::default().cell(-4, 9), Vec2::new(-4.0, 9.0));
}

#[test]
fn places_near_the_origin_keep_fine_detail() {
    // A millimetre of a model is 0.0124 world units, 1/1935 of a cell: far out,
    // an `f32` of the whole count couldn't tell it apart.
    let fine = 1.0 / 2000.0;
    let drawn = FAR.cells(212_556.0 + fine, 22_358.0);
    assert!((drawn.x - (1.0 + fine as f32)).abs() < 1e-6);
    let units = FAR.units((212_556 * 240 + 1, 22_358 * 240));
    assert!((units.x - (1.0 + 1.0 / 240.0)).abs() < 1e-6);
    assert_eq!(units.y, 0.0);
}

#[test]
fn going_back_finds_the_same_place() {
    assert_eq!(FAR.cell_of(FAR.cell(212_501, 22_400)), (212_501, 22_400));
    assert_eq!(FAR.cell_of(Vec2::new(0.49, -0.51)), (212_555, 22_357));
    let spot = (212_556 * 240 + 17, 22_357 * 240 + 200);
    assert_eq!(FAR.units_of(FAR.units(spot)), spot);
}
