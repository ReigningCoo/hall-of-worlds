use super::*;

#[test]
fn only_a_title_marks_a_development_copy() {
    assert!(has_title(Some("Dev:")));
    assert!(!has_title(Some("  ")));
    assert!(!has_title(None));
}

#[test]
fn room_is_left_for_the_bars_at_any_scale() {
    let screen = UVec2::new(2880, 1800);
    assert_eq!(room_on(screen, 1.0), Vec2::new(2880.0, 1720.0));
    assert_eq!(room_on(screen, 2.0), Vec2::new(1440.0, 820.0));
}
