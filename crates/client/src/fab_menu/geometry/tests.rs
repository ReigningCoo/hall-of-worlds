use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::*;

const C: Vec2 = Vec2::new(500.0, 400.0);

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

#[test]
fn the_first_place_is_at_twelve_and_they_go_clockwise() {
    let top = place(C, RING, angle(0.0, 0, STEP));
    assert!(near(top.x, C.x) && near(top.y, C.y - RING));
    let right = place(C, RING, angle(0.0, 3, STEP));
    assert!(near(right.x, C.x + RING) && near(right.y, C.y));
    assert!(near(angle(0.0, 12, STEP), 0.0));
}

#[test]
fn bearing_is_clockwise_from_the_top() {
    assert!(near(bearing(C, C + Vec2::new(0.0, -10.0)), 0.0));
    assert!(near(bearing(C, C + Vec2::new(10.0, 0.0)), FRAC_PI_2));
    assert!(near(bearing(C, C + Vec2::new(0.0, 10.0)), PI));
    assert!(near(bearing(C, C + Vec2::new(-10.0, 0.0)), 3.0 * FRAC_PI_2));
}

#[test]
fn a_whole_wedge_answers() {
    let angles: Vec<f32> = (0..4).map(|i| angle(0.0, i, STEP)).collect();
    // Just inside the first wedge's edge, near the centre and far out.
    let edge = STEP / 2.0 - 0.01;
    for distance in [DEAD + 1.0, RING, OUTER_LIMIT - 1.0] {
        let at = place(C, distance, edge);
        assert_eq!(zone(C, at, &angles, None), Zone::Inner(0));
    }
    // Wrapping round past 12 o'clock to the left belongs to the first too.
    assert_eq!(
        zone(C, place(C, RING, TAU - 0.2), &angles, None),
        Zone::Inner(0)
    );
    // The gap after the last item answers nothing.
    assert_eq!(zone(C, place(C, RING, PI), &angles, None), Zone::Outside);
}

#[test]
fn the_centre_and_beyond_are_nothing() {
    let angles = [0.0];
    assert_eq!(
        zone(C, C + Vec2::new(3.0, 3.0), &angles, None),
        Zone::Centre
    );
    let far = place(C, OUTER_LIMIT + 5.0, 0.0);
    assert_eq!(zone(C, far, &angles, None), Zone::Outside);
}

#[test]
fn an_open_submenu_takes_the_outer_band() {
    let inner = [0.0, STEP];
    let outer = submenu_angles(STEP, 3);
    let at = place(C, OUTER_RING, outer[2]);
    assert_eq!(zone(C, at, &inner, Some(&outer)), Zone::Outer(2));
    // Inside the first ring's band, the first ring still answers.
    let at = place(C, RING, 0.0);
    assert_eq!(zone(C, at, &inner, Some(&outer)), Zone::Inner(0));
}

#[test]
fn submenus_keep_the_pixel_spacing_clockwise_from_their_parent() {
    let angles = submenu_angles(STEP * 2.0, 4);
    assert!(near(angles[0], STEP * 2.0));
    let a = place(C, OUTER_RING, angles[0]);
    let b = place(C, OUTER_RING, angles[1]);
    let first_a = place(C, RING, 0.0);
    let first_b = place(C, RING, STEP);
    assert!((a.distance(b) - first_a.distance(first_b)).abs() < 0.5);
    assert!(angles[1] > angles[0]);
    // Past 12 o'clock it wraps.
    let wrapped = submenu_angles(TAU - 0.01, 2);
    assert!(wrapped[1] < 1.0);
}

#[test]
fn near_an_edge_the_menu_is_pushed_in() {
    let window = Vec2::new(1000.0, 800.0);
    let extent = extent(false);
    let at = clamp_centre(Vec2::new(10.0, 790.0), window, extent);
    assert!(near(at.x, extent) && near(at.y, 800.0 - extent));
    // In the middle, it stays where it was.
    let at = clamp_centre(Vec2::new(500.0, 400.0), window, extent);
    assert_eq!(at, Vec2::new(500.0, 400.0));
    // A window too small: in its middle.
    let at = clamp_centre(Vec2::new(10.0, 10.0), Vec2::new(200.0, 200.0), extent);
    assert_eq!(at, Vec2::new(100.0, 100.0));
    assert!(super::extent(true) > extent);
}
