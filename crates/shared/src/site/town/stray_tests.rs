use super::*;

/// Only road is taken up, only where some was left, and off the level nothing.
#[test]
fn road_left_behind_is_taken_up() {
    let extras = (0, workshop::Workshops::NONE);
    let mut town = Town::new(Seed::new(5), 20, [true; 4], None, extras);
    town.level.set(1, 1, ROADS[0].0);
    town.level.set(2, 1, ROADS[0].0);
    town.level.set(3, 1, Cell::Wall);
    town.stray = vec![(1, 1), (3, 1), (-50, 1)];
    town.clear_stray_road();
    assert_eq!(town.level.cell(1, 1), Cell::Ground);
    assert!(town.level.cell(2, 1).is_road());
    assert_eq!(town.level.cell(3, 1), Cell::Wall);
}

/// Side roads are given up as towns grow; what is noted of them is in no road
/// that stayed, and none of it is road once the town is finished.
#[test]
fn finished_towns_have_none() {
    for seed in 0..60 {
        let extras = (1, workshop::Workshops::for_size(60));
        let mut town = Town::new(Seed::new(seed), 60, [true; 4], None, extras);
        let (arms, middle, main) = town.lay_out();
        let stray = town.stray.clone();
        for road in &town.roads {
            let own = road.area(road.along.0, road.along.1);
            assert!(!own.cells().any(|at| stray.contains(&at)), "seed {seed}");
        }
        let level = town.finish(arms, middle, main).level;
        for (x, y) in stray {
            let left = level.contains(x, y) && level.cell(x, y).is_road();
            assert!(!left, "seed {seed}: ({x}, {y})");
        }
    }
}
