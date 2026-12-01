use super::*;

#[test]
fn slopes_come_from_the_heights_either_side() {
    // Two points across, one row, rising 2 a point eastwards, one apart.
    let mut relief = Relief::new(2, 1, 0.0);
    for row in -1..=1 {
        for column in -1..=2 {
            relief.set(column, row, 10.0 + 2.0 * column as f64);
        }
    }
    assert_eq!(relief.slopes(1), [[2.0, 0.0], [2.0, 0.0]]);
    // The same heights four points apart slope a quarter as steeply.
    assert_eq!(relief.slopes(4), [[0.5, 0.0], [0.5, 0.0]]);
}

#[test]
fn water_is_flat_however_deep() {
    let mut relief = Relief::new(1, 1, 40.0);
    relief.set(-1, 0, 5.0);
    relief.set(1, 0, 30.0);
    relief.set(0, -1, 0.0);
    relief.set(0, 1, 39.0);
    assert_eq!(relief.slopes(1), [[0.0, 0.0]]);
    // The shore: land beside the water slopes up from the water's level.
    relief.set(1, 0, 44.0);
    assert_eq!(relief.slopes(1), [[2.0, 0.0]]);
}
