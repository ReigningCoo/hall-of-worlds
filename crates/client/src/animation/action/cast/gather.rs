//! Each effect's flourish while the power is gathered (`Gather`), moving in
//! its own cycle `since` seconds after it began, and how it is finished when
//! it is not sent by a where (a spell on oneself).

use std::f32::consts::TAU;

use super::key::{Key, both, hand, key};
use super::moves::Gather;

/// The flourish held, before its cycle.
fn held(gather: Gather) -> Key {
    match gather {
        Gather::Fire => both(hand(0.5, 0.25, 2.3, -0.5), (-0.35, -0.05, 0.0)),
        Gather::Water => both(hand(1.3, 0.3, 0.9, 0.3), (0.0, 0.05, 0.0)),
        Gather::Air => both(hand(1.5, 0.4, 0.3, 0.2), (0.0, 0.0, 0.0)),
        Gather::Earth => Key {
            stamp: 1.0,
            ..both(hand(2.7, 0.4, 0.5, 0.0), (0.0, -0.1, 0.0))
        },
        Gather::Claw => both(hand(1.7, 0.35, 1.0, -0.9), (0.0, 0.1, 0.0)),
        Gather::Palms => both(hand(0.9, 0.6, 0.6, 0.9), (0.0, -0.05, 0.0)),
        Gather::Void => both(hand(1.4, -0.55, 0.6, 0.3), (0.0, 0.05, 0.0)),
        Gather::Light => key(
            hand(2.9, 0.2, 0.2, 0.6),
            hand(0.6, 0.5, 0.8, 0.0),
            (0.1, -0.1, 0.0),
        ),
        Gather::Mind => key(
            hand(2.0, 0.5, 2.5, 0.0),
            hand(1.2, 0.8, 0.4, 0.5),
            (0.1, 0.0, 0.0),
        ),
        Gather::Ward => both(hand(1.3, -0.3, 1.7, 0.5), (0.0, 0.0, 0.0)),
        Gather::Lift => both(hand(0.6, 0.9, 0.2, -0.6), (0.0, -0.05, 0.0)),
        Gather::Plain => both(hand(1.0, 0.3, 1.2, 0.2), (0.0, 0.0, 0.0)),
    }
}

/// The flourish `since` seconds into gathering: held, moving in its cycle.
pub(super) fn gathered(gather: Gather, since: f32) -> Key {
    let mut key = held(gather);
    let wave = |hertz: f32| (since * hertz * TAU).sin();
    let other_wave = |hertz: f32| (since * hertz * TAU).cos();
    match gather {
        // Fists pumping at the hips.
        Gather::Fire => {
            key.main.elbow += 0.15 * wave(2.5);
            key.other.elbow -= 0.15 * wave(2.5);
            key.twist += 0.05 * wave(1.25);
        }
        // Each hand round in a circle, the two opposite.
        Gather::Water => {
            key.main.pitch += 0.35 * wave(0.9);
            key.main.out += 0.35 * other_wave(0.9);
            key.other.pitch -= 0.35 * wave(0.9);
            key.other.out -= 0.35 * other_wave(0.9);
            key.twist += 0.12 * wave(0.9);
        }
        // Both arms sweeping across together, the trunk with them.
        Gather::Air => {
            key.main.out += 0.8 * wave(0.7);
            key.other.out -= 0.8 * wave(0.7);
            key.twist += 0.3 * wave(0.7);
        }
        Gather::Earth => {
            key.main.pitch += 0.08 * wave(1.0);
            key.other.pitch += 0.08 * wave(1.0);
        }
        // Clawing pulls, one hand then the other.
        Gather::Claw => {
            key.main.elbow += 0.6 * wave(1.2).max(0.0);
            key.other.elbow += 0.6 * (-wave(1.2)).max(0.0);
            key.main.pitch -= 0.2 * wave(1.2).max(0.0);
            key.other.pitch -= 0.2 * (-wave(1.2)).max(0.0);
        }
        Gather::Palms | Gather::Lift => {
            key.main.pitch += 0.15 * wave(0.5);
            key.other.pitch += 0.15 * wave(0.5);
        }
        Gather::Void | Gather::Ward | Gather::Plain => {
            key.main.out += 0.04 * wave(3.0);
            key.other.out += 0.04 * wave(3.0);
        }
        Gather::Light => key.main.out += 0.15 * wave(0.8),
        Gather::Mind => key.other.out += 0.4 * wave(0.6),
    }
    key
}

/// A flourish finished where it is, sent by no where.
pub(super) fn finished(gather: Gather) -> Key {
    match gather {
        // A punch.
        Gather::Fire => key(
            hand(1.6, -0.1, 0.0, -0.5),
            hand(0.5, 0.25, 2.3, -0.5),
            (0.5, 0.1, 0.1),
        ),
        Gather::Water => both(hand(1.4, 0.1, 0.2, 0.6), (0.0, 0.1, 0.05)),
        Gather::Air => both(hand(1.5, 1.4, 0.1, 0.3), (-0.3, 0.0, 0.0)),
        // The knee stamped down, both hands pushed to the ground.
        Gather::Earth => both(hand(0.7, 0.3, 0.1, 1.0), (0.0, 0.3, 0.0)),
        Gather::Claw => both(hand(0.8, 0.4, 2.0, -0.9), (0.0, -0.1, 0.0)),
        Gather::Palms => both(hand(1.9, 0.5, 0.3, 1.0), (0.0, -0.1, 0.0)),
        // Pulled apart.
        Gather::Void => both(hand(1.5, 1.4, 0.2, 0.6), (0.0, -0.05, 0.0)),
        Gather::Light => both(hand(2.8, 0.7, 0.1, 0.6), (0.0, -0.1, 0.0)),
        Gather::Mind => key(
            hand(1.6, 0.2, 0.4, 0.6),
            hand(1.2, 0.8, 0.4, 0.5),
            (0.2, 0.05, 0.0),
        ),
        Gather::Ward => both(hand(1.5, -0.35, 1.0, 0.6), (0.0, 0.1, 0.0)),
        Gather::Lift => both(hand(2.2, 1.1, 0.1, 0.6), (0.0, -0.1, 0.0)),
        Gather::Plain => key(
            hand(1.5, 0.0, 0.1, 0.5),
            hand(0.6, 0.3, 1.0, 0.0),
            (0.2, 0.05, 0.0),
        ),
    }
}
