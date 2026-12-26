use super::*;

#[test]
fn it_fills_the_width_and_covers_the_height() {
    for window in [
        Vec2::new(1920.0, 1080.0),
        Vec2::new(2340.0, 1080.0),
        Vec2::new(2560.0, 1080.0),
        Vec2::new(1024.0, 768.0),
    ] {
        let place = HallPlace::in_window(window);
        assert_eq!((place.left, place.size.x), (0.0, window.x));
        assert!(place.size.y >= window.y - 0.01);
        assert!(!place.fades);
    }
}

#[test]
fn squarer_windows_cut_both_sides_alike() {
    let window = Vec2::new(900.0, 900.0);
    let place = HallPlace::in_window(window);
    assert_eq!(place.size, Vec2::new(1200.0, 900.0));
    assert_eq!(place.left, -150.0);
    assert!(!place.fades);
}

#[test]
fn very_wide_windows_have_stars_either_side() {
    let place = HallPlace::in_window(Vec2::new(3840.0, 1080.0));
    assert_eq!((place.left, place.size.x), (300.0, 3240.0));
    assert!(place.fades);
}
