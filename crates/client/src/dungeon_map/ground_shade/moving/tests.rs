use bevy::prelude::*;
use shared::flight::Flight;

use super::{body_patch, standing_patch};

/// It reaches past the base it is under, and is wider and fainter the higher
/// its creature flies.
#[test]
fn wider_and_fainter_under_a_flyer() {
    let radius = 0.3;
    let of = |flight| standing_patch(Vec2::ZERO, radius, flight);
    let reach = |flight| of(flight).half.x + of(flight).soft;
    assert!(reach(None) > radius);
    assert_eq!(of(None), of(Some(Flight::Landed)));
    assert!(reach(Some(Flight::Low)) > reach(None));
    assert!(reach(Some(Flight::High)) > reach(Some(Flight::Low)));
    assert!(of(Some(Flight::High)).dark < of(Some(Flight::Low)).dark);
    assert!(of(Some(Flight::Low)).dark < of(None).dark);
}

/// A body's patch grows long the way it lies as it falls.
#[test]
fn long_under_a_body() {
    let standing = body_patch(Vec2::ZERO, 0.3, Vec2::Y, 0.0);
    let lying = body_patch(Vec2::ZERO, 0.3, Vec2::Y, 1.0);
    assert_eq!(standing.half.x, standing.half.y);
    assert!(lying.half.x > lying.half.y * 2.0);
    assert_eq!(lying.along, Vec2::Y);
}
