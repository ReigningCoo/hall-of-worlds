use super::*;

#[test]
fn physical_pixels_become_the_interfaces_own() {
    let area = SafeArea {
        left: 132.0,
        top: 0.0,
        right: 66.0,
        bottom: 33.0,
    };
    // A phone at 3× with the interface at 1.1.
    let ui = area.in_ui_pixels(3.0, 1.1);
    assert!((ui.left - 40.0).abs() < 1e-4);
    assert!((ui.right - 20.0).abs() < 1e-4);
    assert!((ui.bottom - 10.0).abs() < 1e-4);
    assert_eq!(ui.top, 0.0);
}

#[test]
fn only_sides_in_pixels_move_in() {
    let area = SafeArea {
        left: 40.0,
        top: 10.0,
        right: 20.0,
        bottom: 5.0,
    };
    // A top strip: from the left and right edges and the top.
    let strip = [Val::Px(0.0), Val::Px(0.0), Val::Px(0.0), Val::Auto];
    assert_eq!(
        pushed_in(strip, area),
        [Val::Px(40.0), Val::Px(10.0), Val::Px(20.0), Val::Auto]
    );
    let shares = [Val::Percent(10.0), Val::Auto, Val::Auto, Val::Px(8.0)];
    assert_eq!(
        pushed_in(shares, area),
        [Val::Percent(10.0), Val::Auto, Val::Auto, Val::Px(13.0)]
    );
    // No safe area (desktops): nothing moves.
    assert_eq!(pushed_in(strip, SafeArea::default()), strip);
}
