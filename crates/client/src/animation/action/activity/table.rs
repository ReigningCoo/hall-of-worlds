//! Every activity's loop (`Row`), one row each: a later activity is a new
//! row here and a name in `Activity`. Angles in radians, as melee moves'
//! (`limb.rs`): an arm's pitch from hanging (π/2 straight ahead), out to its
//! own side (across the body when negative), the elbow's bend.

use super::Activity;
use super::key::{Key, Row};
use crate::animation::action::melee::Arm;

const fn arm(pitch: f32, out: f32, elbow: f32) -> Arm {
    Arm { pitch, out, elbow }
}

/// A key: its place in the loop, both arms, and `(lean, twist, crouch, head)`.
const fn key(
    at: f32,
    right: Arm,
    left: Arm,
    (lean, twist, crouch, head): (f32, f32, f32, f32),
) -> Key {
    Key {
        at,
        right,
        left,
        lean,
        twist,
        crouch,
        head,
    }
}

/// An arm hanging easy at the side.
const HANG: Arm = arm(0.15, 0.1, 0.25);
/// A hand held before the body, steadying the work.
const STEADY: Arm = arm(0.95, -0.3, 1.5);

const CHOP: [Key; 3] = [
    key(0.0, arm(1.2, 0.4, 0.6), STEADY, (0.05, 0.0, 0.0, 0.1)),
    key(
        0.55,
        arm(2.4, 1.15, 1.2),
        arm(0.9, -0.2, 1.3),
        (-0.05, -0.5, 0.0, 0.05),
    ),
    key(
        0.8,
        arm(1.3, -0.45, 0.2),
        arm(0.7, 0.1, 0.9),
        (0.15, 0.45, 0.0, 0.15),
    ),
];
const SPLIT: [Key; 3] = [
    key(
        0.0,
        arm(1.0, 0.1, 0.6),
        arm(1.0, -0.1, 0.6),
        (0.2, 0.0, 0.15, 0.2),
    ),
    key(
        0.55,
        arm(2.9, 0.15, 1.3),
        arm(2.7, -0.2, 1.4),
        (-0.1, -0.1, 0.0, 0.0),
    ),
    key(
        0.8,
        arm(0.95, -0.05, 0.1),
        arm(0.95, -0.3, 0.3),
        (0.35, 0.1, 0.3, 0.3),
    ),
];
const HAMMER: [Key; 2] = [
    key(0.0, arm(2.0, 0.45, 1.7), STEADY, (0.25, -0.1, 0.0, 0.35)),
    key(0.5, arm(1.1, 0.2, 0.7), STEADY, (0.3, 0.05, 0.0, 0.4)),
];
const STIR: [Key; 4] = [
    key(
        0.0,
        arm(1.0, 0.35, 1.3),
        arm(0.9, -0.2, 1.6),
        (0.2, 0.0, 0.0, 0.35),
    ),
    key(
        0.25,
        arm(1.2, 0.05, 1.1),
        arm(0.9, -0.2, 1.6),
        (0.25, 0.1, 0.0, 0.35),
    ),
    key(
        0.5,
        arm(1.05, -0.3, 1.3),
        arm(0.9, -0.2, 1.6),
        (0.2, 0.15, 0.0, 0.35),
    ),
    key(
        0.75,
        arm(0.85, 0.05, 1.5),
        arm(0.9, -0.2, 1.6),
        (0.15, 0.05, 0.0, 0.35),
    ),
];
const KNEAD: [Key; 2] = [
    key(
        0.0,
        arm(1.05, -0.15, 1.6),
        arm(1.05, -0.15, 1.6),
        (0.3, 0.0, 0.0, 0.3),
    ),
    key(
        0.5,
        arm(0.8, -0.15, 0.6),
        arm(0.8, -0.15, 0.6),
        (0.5, 0.0, 0.0, 0.4),
    ),
];
const SAW: [Key; 2] = [
    key(
        0.0,
        arm(0.75, 0.25, 1.9),
        arm(0.85, -0.35, 1.2),
        (0.35, -0.2, 0.0, 0.35),
    ),
    key(
        0.5,
        arm(1.3, 0.1, 0.4),
        arm(0.85, -0.35, 1.2),
        (0.4, 0.15, 0.0, 0.35),
    ),
];
const SEW: [Key; 3] = [
    key(
        0.0,
        arm(1.0, -0.35, 1.9),
        arm(1.0, -0.4, 1.9),
        (0.15, 0.0, 0.0, 0.45),
    ),
    key(
        0.45,
        arm(1.5, 0.55, 1.1),
        arm(1.0, -0.4, 1.9),
        (0.1, 0.1, 0.0, 0.35),
    ),
    key(
        0.7,
        arm(1.2, 0.1, 1.6),
        arm(1.0, -0.4, 1.9),
        (0.15, 0.05, 0.0, 0.45),
    ),
];
const BLOW: [Key; 2] = [
    key(
        0.0,
        arm(1.3, -0.35, 2.0),
        arm(1.45, -0.1, 1.2),
        (0.0, 0.0, 0.0, 0.0),
    ),
    key(
        0.5,
        arm(1.25, -0.3, 2.1),
        arm(1.35, -0.05, 1.3),
        (0.05, 0.1, 0.0, 0.05),
    ),
];
const SCOOP: [Key; 3] = [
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
const KINDLE: [Key; 2] = [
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
const PICK: [Key; 3] = [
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
const BUTCHER: [Key; 2] = [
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
const EAT: [Key; 3] = [
    key(0.0, arm(0.7, -0.15, 1.2), HANG, (0.05, 0.0, 0.0, 0.1)),
    key(0.35, arm(0.95, -0.45, 2.45), HANG, (0.05, 0.1, 0.0, 0.0)),
    key(0.6, arm(0.95, -0.45, 2.45), HANG, (0.05, 0.1, 0.0, 0.05)),
];
const DRINK: [Key; 3] = [
    key(0.0, arm(0.8, -0.2, 1.4), HANG, (0.0, 0.0, 0.0, 0.0)),
    key(0.35, arm(1.25, -0.4, 2.3), HANG, (-0.1, 0.1, 0.0, -0.35)),
    key(0.75, arm(1.3, -0.4, 2.25), HANG, (-0.12, 0.1, 0.0, -0.4)),
];
const SET_DOWN: [Key; 2] = [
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

/// Each activity's loop.
pub(super) fn row(activity: Activity) -> Row {
    let row = |keys: &'static [Key], period, least| Row {
        keys,
        period,
        least,
        strike: None,
    };
    match activity {
        Activity::Chop => Row {
            strike: Some(0.8),
            ..row(&CHOP, 1.1, 0.0)
        },
        Activity::Split => Row {
            strike: Some(0.8),
            ..row(&SPLIT, 1.2, 0.0)
        },
        Activity::Hammer => row(&HAMMER, 0.7, 0.0),
        Activity::Stir => row(&STIR, 1.6, 0.0),
        Activity::Knead => row(&KNEAD, 1.2, 0.0),
        Activity::Saw => row(&SAW, 0.9, 0.0),
        Activity::Sew => row(&SEW, 1.4, 0.0),
        Activity::Blow => row(&BLOW, 1.5, 0.0),
        Activity::Scoop => row(&SCOOP, 2.0, 1.5),
        Activity::Kindle => row(&KINDLE, 1.4, 1.5),
        Activity::Pick => row(&PICK, 1.0, 1.0),
        Activity::Butcher => row(&BUTCHER, 0.8, 1.0),
        Activity::Eat => row(&EAT, 1.2, 2.4),
        Activity::Drink => row(&DRINK, 2.0, 2.0),
        Activity::SetDown => row(&SET_DOWN, 1.4, 1.4),
    }
}
