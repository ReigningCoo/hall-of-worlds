use super::*;

#[test]
fn the_picture_unpacks_at_the_shape_the_name_is_drawn_in() {
    assert_eq!(unpack().size().as_vec2(), NAME_SHAPE);
}

#[test]
fn the_name_keeps_its_share_of_any_window() {
    for window in [
        Vec2::new(1920.0, 1080.0),
        Vec2::new(1024.0, 768.0),
        Vec2::new(3840.0, 1080.0),
        Vec2::new(375.0, 812.0),
    ] {
        let size = name_size(window);
        assert!(size.x <= window.x * WIDTH_SHARE + 0.01);
        assert!(size.x <= window.y * WIDTH_BY_HEIGHT + 0.01);
        // All of it on the window, at the top.
        assert!(window.y * MIDDLE_SHARE > size.y / 2.0);
    }
}

#[test]
fn the_browsers_page_draws_it_the_same_size() {
    let page = include_str!("../../../../../index.html");
    let width = format!(
        "min({}vw, {}vh)",
        (WIDTH_SHARE * 100.0).round(),
        (WIDTH_BY_HEIGHT * 100.0).round()
    );
    assert!(page.contains(&width), "index.html has no width: {width}");
}
