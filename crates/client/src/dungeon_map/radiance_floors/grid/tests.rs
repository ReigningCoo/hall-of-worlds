use super::*;

fn ask() -> GridAsk {
    GridAsk::default()
}

/// Cascade `i`'s probe centres along x over the grid, in level units.
fn centres(grid: &Grid, i: u32, origin: i64) -> Vec<f64> {
    let spacing = f64::from(grid.spacing()) * f64::from(1u32 << i);
    let start = f64::from(grid.min.x) + origin as f64 * f64::from(CELL_SIZE);
    (0..grid.probes.x >> i)
        .map(|n| start + (n as f64 + 0.5) * spacing)
        .collect()
}

#[test]
fn four_probes_a_cell_close_up() {
    let mask = (Vec2::new(-100.0, -80.0), Vec2::new(300.0, 200.0));
    let grid = grid_for(mask, (0, 0), ask());
    assert_eq!(grid.spacing(), CELL_SIZE / 4.0);
    assert!(grid.min.cmple(mask.0).all() && grid.max.cmpge(mask.1).all());
    assert_eq!(grid.probes % 32, UVec2::ZERO);
}

#[test]
fn moving_the_mask_keeps_every_cascade_on_the_same_points() {
    let a = grid_for(
        (Vec2::new(-100.0, 0.0), Vec2::new(300.0, 200.0)),
        (0, 0),
        ask(),
    );
    let b = grid_for(
        (Vec2::new(37.5, 13.0), Vec2::new(390.0, 260.0)),
        (0, 0),
        ask(),
    );
    for i in 0..5 {
        let (one, two) = (centres(&a, i, 0), centres(&b, i, 0));
        let on = |x: f64| one.iter().any(|y| (x - y).abs() < 1.0e-3);
        assert!(
            two.iter()
                .filter(|x| **x <= one[one.len() - 1])
                .all(|x| on(*x))
        );
    }
}

#[test]
fn the_drawing_origin_moving_keeps_the_points() {
    let mask = (Vec2::new(-100.0, 0.0), Vec2::new(300.0, 200.0));
    let a = grid_for(mask, (0, 0), ask());
    // The origin moves 7 cells: the same level place is 7 cells less here.
    let moved = (
        mask.0 - Vec2::X * 7.0 * CELL_SIZE,
        mask.1 - Vec2::X * 7.0 * CELL_SIZE,
    );
    let b = grid_for(moved, (7, 0), ask());
    let (one, two) = (centres(&a, 4, 0), centres(&b, 4, 7));
    assert!(
        two.iter()
            .all(|x| one.iter().any(|y| (x - y).abs() < 1.0e-3))
    );
}

#[test]
fn far_out_the_spacing_doubles_under_the_cap() {
    let mask = (Vec2::ZERO, Vec2::splat(CELL_SIZE * 200.0));
    let grid = grid_for(mask, (0, 0), ask());
    assert!(grid.probes.max_element() <= 256);
    assert_eq!(grid.spacing(), CELL_SIZE);
}

#[test]
fn far_from_the_level_origin_still_snaps() {
    let origin = (3_000_000, -2_000_000);
    let grid = grid_for(
        (Vec2::new(-90.0, -50.0), Vec2::new(90.0, 50.0)),
        origin,
        ask(),
    );
    let top = f64::from(grid.spacing()) * 16.0;
    let level = f64::from(grid.min.x) + origin.0 as f64 * f64::from(CELL_SIZE);
    assert!((level / top - (level / top).round()).abs() < 1.0e-3);
}
