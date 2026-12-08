//! Where a cast is at a moment: gathering towards its first move through the
//! wind-up, each move released as the server resolves its beat and held, then
//! turned into gathering the next; eased in through the wind-up and out once
//! it is over.

use super::gather::gathered;
use super::key::{Key, between, smooth};
use super::moves::Gather;
use super::release::{held_seconds, release_seconds, released, wound};
use super::spell_cast::SpellCast;

/// The shortest wind-up shown, in seconds, and the one assumed without one.
const MIN_WIND: f32 = 0.25;
const WIND: f32 = 0.5;
/// Seconds from a release held to gathering the next.
const TURN: f32 = 0.45;
/// Seconds to ease out once it is over.
const OUT: f32 = 0.4;
/// Seconds with no news after which a cast is taken to be over (an onlooker
/// who lost sight of the caster).
const STALE: f32 = 6.0;

/// The pose of `cast` at `now`, moves from `upto` on not yet released.
pub(super) fn key_at(cast: &SpellCast, times: &[Option<f32>], upto: usize, now: f32) -> Key {
    let last = (0..upto.min(times.len()))
        .rev()
        .find_map(|at| times[at].filter(|&time| time <= now).map(|time| (at, time)));
    let Some((at, time)) = last else {
        let gather = cast.moves.first().map_or(Gather::Plain, |one| one.gather);
        return gathered(gather, now - cast.begun);
    };
    let release = cast.moves[at].release;
    let to = released(release);
    let since = now - time;
    let took = release_seconds(release);
    if since < took {
        let from = wound(release, key_at(cast, times, at, time));
        return between(&from, &to, smooth(since / took));
    }
    let after = since - took - held_seconds(release);
    match cast.moves.get(at + 1) {
        Some(next) if !next.chained && cast.over.is_none() && after > 0.0 => {
            between(&to, &gathered(next.gather, after), smooth(after / TURN))
        }
        _ => to,
    }
}

/// How much of the cast shows at `now`, its wind-up ending at `lands` if
/// known; `None` once it has eased out.
pub(super) fn weight(
    cast: &SpellCast,
    times: &[Option<f32>],
    lands: Option<f32>,
    now: f32,
) -> Option<f32> {
    let wind = lands.map_or(WIND, |lands| (lands - cast.begun).max(MIN_WIND));
    let weight_in = smooth((now - cast.begun) / wind);
    let last = times
        .iter()
        .enumerate()
        .rev()
        .find_map(|(at, time)| time.map(|time| (at, time)));
    // The last release seen through before easing out.
    let settled = last.map_or(cast.begun, |(at, time)| {
        let release = cast.moves[at].release;
        time + release_seconds(release) + held_seconds(release)
    });
    let latest = last.map_or(cast.begun, |(_, time)| time);
    let end = match cast.over {
        Some(over) => Some(over.max(settled)),
        None => (now > latest + STALE).then_some(latest + STALE),
    };
    let Some(end) = end else {
        return Some(weight_in);
    };
    let out = 1.0 - smooth((now - end) / OUT);
    (out > 0.0).then_some(weight_in.min(out))
}
