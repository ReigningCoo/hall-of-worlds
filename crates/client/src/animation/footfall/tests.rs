use bevy::prelude::*;
use shared::body::{Role, Side};

use super::super::gait::Body;
use super::super::gait::body::Chain;
use super::came_down;

fn two_legs(upper: bool) -> Body {
    let leg = |side| Chain {
        joints: vec![0],
        role: Role::Leg,
        side,
        nth: 0,
        upper,
        sprawl: false,
        reach: 900.0,
        out: Vec3::NEG_Y,
    };
    Body {
        legs: vec![leg(Side::Left), leg(Side::Right)],
        ..Body::default()
    }
}

#[test]
fn a_lifted_foot_coming_down_while_walking_is_a_step() {
    let body = two_legs(false);
    let before = [(0.2, 0.1), (-0.3, 0.0)];
    let after = [(0.3, 0.0), (-0.2, 0.0)];
    assert!(came_down(&body, &before, &after, 1.0, 0.0));
}

#[test]
fn feet_staying_down_or_lifting_make_no_step() {
    let body = two_legs(false);
    let down = [(0.2, 0.0), (-0.3, 0.0)];
    let lifting = [(0.3, 0.1), (-0.2, 0.0)];
    assert!(!came_down(&body, &down, &down, 1.0, 0.0));
    assert!(!came_down(&body, &down, &lifting, 1.0, 0.0));
}

#[test]
fn settling_flying_and_upper_legs_make_no_step() {
    let before = [(0.2, 0.1), (-0.3, 0.0)];
    let after = [(0.3, 0.0), (-0.2, 0.0)];
    let body = two_legs(false);
    assert!(!came_down(&body, &before, &after, 0.2, 0.0));
    assert!(!came_down(&body, &before, &after, 1.0, 500.0));
    assert!(!came_down(&two_legs(true), &before, &after, 1.0, 0.0));
}
