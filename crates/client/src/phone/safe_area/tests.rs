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

fn area(left: f32, top: f32, right: f32, bottom: f32) -> SafeArea {
    SafeArea {
        left,
        top,
        right,
        bottom,
    }
}

#[test]
fn a_curved_ipads_top_is_as_far_in_as_its_bottom() {
    let ipad = area(0.0, 0.0, 0.0, 40.0).clear_of_corners();
    assert_eq!(ipad, area(0.0, 40.0, 0.0, 40.0));
    // Already further in: kept.
    let further = area(0.0, 48.0, 0.0, 40.0);
    assert_eq!(further.clear_of_corners(), further);
}

#[test]
fn other_screens_tops_stay() {
    // An iPhone held sideways, and an iPad with a home button.
    for screen in [area(177.0, 0.0, 177.0, 63.0), SafeArea::default()] {
        assert_eq!(screen.clear_of_corners(), screen);
    }
}
