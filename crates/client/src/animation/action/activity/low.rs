//! The rows of `table.rs` done low, at or near the ground: collecting water,
//! making a campfire, picking, butchering, setting down and picking up.

use super::key::Key;
use super::table::{arm, key};

pub(super) const SCOOP: [Key; 3] = [
    key(
        0.0,
        arm(0.8, 0.0, 0.3),
        arm(0.8, 0.0, 0.3),
        (0.55, 0.0, 1.0, 0.4),
    ),
    key(
        0.45,
        arm(0.6, -0.1, 0.5),
        arm(0.6, -0.1, 0.5),
        (0.65, 0.0, 1.05, 0.5),
    ),
    key(
        0.75,
        arm(1.2, -0.1, 1.6),
        arm(1.2, -0.1, 1.6),
        (0.45, 0.0, 0.95, 0.3),
    ),
];

pub(super) const KINDLE: [Key; 2] = [
    key(
        0.0,
        arm(0.75, 0.1, 0.4),
        arm(0.85, -0.2, 0.7),
        (0.6, -0.1, 1.1, 0.5),
    ),
    key(
        0.5,
        arm(0.9, -0.15, 0.7),
        arm(0.7, 0.15, 0.4),
        (0.6, 0.1, 1.1, 0.5),
    ),
];

pub(super) const PICK: [Key; 3] = [
    key(
        0.0,
        arm(0.65, -0.1, 0.2),
        arm(0.4, 0.1, 0.8),
        (0.5, 0.1, 0.85, 0.45),
    ),
    key(
        0.5,
        arm(0.55, 0.05, 0.3),
        arm(0.4, 0.1, 0.8),
        (0.55, 0.15, 0.9, 0.5),
    ),
    key(
        0.75,
        arm(0.95, -0.1, 1.3),
        arm(0.4, 0.1, 0.8),
        (0.45, 0.05, 0.85, 0.4),
    ),
];

pub(super) const BUTCHER: [Key; 2] = [
    key(
        0.0,
        arm(0.8, 0.0, 0.7),
        arm(0.7, -0.25, 0.5),
        (0.6, 0.1, 1.15, 0.55),
    ),
    key(
        0.5,
        arm(0.55, 0.3, 0.9),
        arm(0.7, -0.25, 0.5),
        (0.65, -0.05, 1.15, 0.6),
    ),
];

pub(super) const SET_DOWN: [Key; 2] = [
    key(
        0.0,
        arm(0.6, 0.05, 0.6),
        arm(0.6, 0.05, 0.6),
        (0.4, 0.0, 0.5, 0.3),
    ),
    key(
        0.5,
        arm(0.75, 0.1, 0.2),
        arm(0.75, 0.1, 0.2),
        (0.6, 0.0, 0.9, 0.4),
    ),
];

/// Down to the ground and up again: deeper than setting down, one hand
/// reaching to the ground, the other on the knee.
pub(super) const PICK_UP: [Key; 3] = [
    key(
        0.0,
        arm(0.5, 0.05, 0.3),
        arm(0.5, 0.15, 0.9),
        (0.45, 0.0, 0.6, 0.35),
    ),
    key(
        0.4,
        arm(0.75, 0.0, 0.1),
        arm(0.6, 0.2, 1.0),
        (0.65, 0.1, 1.0, 0.45),
    ),
    key(
        0.65,
        arm(0.85, -0.1, 0.9),
        arm(0.55, 0.15, 0.9),
        (0.5, 0.05, 0.75, 0.35),
    ),
];
