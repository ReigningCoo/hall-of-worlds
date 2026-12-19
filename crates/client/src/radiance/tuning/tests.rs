use super::*;

#[test]
fn times_four_keeps_every_atlas_the_same_size() {
    let tuning = Tuning::default();
    for i in 0..tuning.cascades {
        assert_eq!(tuning.atlas_of(UVec2::splat(256), i), UVec2::splat(512));
    }
    assert_eq!(tuning.tile_of(0), UVec2::splat(2));
    assert_eq!(tuning.tile_of(2), UVec2::splat(8));
}

#[test]
fn times_two_tiles_alternate() {
    let tuning = Tuning {
        branching: 2,
        ..Tuning::default()
    };
    assert_eq!(tuning.tile_of(1), UVec2::new(4, 2));
    assert_eq!(tuning.atlas_of(UVec2::splat(256), 1), UVec2::new(512, 256));
}

#[test]
fn intervals_join_up() {
    for branching in [2, 4] {
        let tuning = Tuning {
            branching,
            ..Tuning::default()
        };
        assert_eq!(tuning.interval_of(0), Vec2::new(0.0, 1.0));
        for i in 1..6 {
            assert_eq!(tuning.interval_of(i).x, tuning.interval_of(i - 1).y);
        }
    }
    let four = Tuning::default();
    assert_eq!(four.interval_of(1), Vec2::new(1.0, 5.0));
}
