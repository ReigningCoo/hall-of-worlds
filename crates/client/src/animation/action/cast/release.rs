//! How each where sends what was gathered (owner, 2026-12-07): Touch reaching
//! out, Missile a thrust, Beam a two-handed push held, Surround arms wide in
//! a turn, Point a raised hand; and how long each is held once sent.

use shared::spell::Where;

use super::gather::finished;
use super::key::{Key, both, hand, key};
use super::moves::Release;

/// The pose a release ends in.
pub(super) fn released(release: Release) -> Key {
    let place = match release {
        Release::Send(place) => place,
        Release::Finish(gather) => return finished(gather),
    };
    match place {
        Where::Touch => key(
            hand(1.35, 0.05, 0.05, 0.7),
            hand(0.5, 0.3, 1.2, 0.0),
            (0.35, 0.2, 0.12),
        ),
        Where::Missile => key(
            hand(1.6, -0.1, 0.0, 0.8),
            hand(0.6, 0.4, 1.8, 0.0),
            (0.5, 0.12, 0.12),
        ),
        Where::Beam => both(hand(1.55, -0.12, 0.08, 0.9), (0.0, 0.15, 0.1)),
        Where::Surround => both(hand(1.55, 1.5, 0.1, 0.5), (TURN, 0.0, 0.0)),
        Where::Point => key(
            hand(2.7, 0.15, 0.15, 0.6),
            hand(0.4, 0.3, 0.4, 0.0),
            (0.1, -0.05, 0.0),
        ),
    }
}

/// How far Surround's turn goes either way of facing ahead.
const TURN: f32 = 0.6;

/// Where a release sets off from, given where it would: Surround's turn
/// begins wound the other way.
pub(super) fn wound(release: Release, mut from: Key) -> Key {
    if release == Release::Send(Where::Surround) {
        from.twist = -TURN;
    }
    from
}

/// Seconds a release takes.
pub(super) fn release_seconds(release: Release) -> f32 {
    match release {
        Release::Send(Where::Surround) => 0.45,
        _ => 0.25,
    }
}

/// Seconds a release is held once it is done: a beam's push longest.
pub(super) fn held_seconds(release: Release) -> f32 {
    match release {
        Release::Send(Where::Beam) => 0.7,
        _ => 0.25,
    }
}
