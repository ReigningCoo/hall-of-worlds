//! Settling when a walk stops: a foot only moves while it is lifted, so each leg
//! left away from upright takes one small step back under its hip, one after
//! another (a leg already in the air first, then the furthest out), while the
//! rest stay planted where they were.

use std::f32::consts::PI;

/// How long each settling step takes, in seconds (four legs or fewer; more
/// legs share `MANY_SECONDS` between them).
const STEP_SECONDS: f32 = 0.15;
const MANY_SECONDS: f32 = 0.6;
/// A leg closer to upright than this (as a sine) and on the ground stays put.
const UPRIGHT: f32 = 0.03;

/// A walk settling: where every leg was when the body stopped, and how long ago.
#[derive(Clone, Debug, Default, PartialEq)]
pub(in crate::animation) struct Settle {
    /// Each leg's sine from upright and lift when it stopped, by `Body::legs`' order.
    from: Vec<(f32, f32)>,
    /// The order the legs step in: each leg's turn.
    turn: Vec<usize>,
    /// Seconds since it stopped.
    pub since: f32,
}

impl Settle {
    /// Settling from the legs as they were (`Walker::legs`).
    pub fn from(legs: &[(f32, f32)]) -> Self {
        let mut order: Vec<usize> = (0..legs.len())
            .filter(|&leg| legs[leg].1 > 0.0 || legs[leg].0.abs() > UPRIGHT)
            .collect();
        // In the air first, then the furthest out.
        order.sort_by(|&a, &b| {
            let key = |leg: usize| (legs[leg].1 > 0.0, legs[leg].0.abs());
            let (a, b) = (key(a), key(b));
            b.0.cmp(&a.0).then(b.1.total_cmp(&a.1))
        });
        let mut turn = vec![usize::MAX; legs.len()];
        for (nth, &leg) in order.iter().enumerate() {
            turn[leg] = nth;
        }
        Self {
            from: legs.to_vec(),
            turn,
            since: 0.0,
        }
    }

    /// Seconds a step takes.
    fn step(&self) -> f32 {
        match self.from.len() {
            0..=4 => STEP_SECONDS,
            legs => MANY_SECONDS / legs as f32,
        }
    }

    /// Whether every leg is back under its hip.
    pub fn done(&self) -> bool {
        let steps = self.turn.iter().filter(|&&turn| turn != usize::MAX).count();
        self.since >= steps as f32 * self.step()
    }

    /// Where leg `leg` is now: its sine from upright and its lift, as `step::leg_at`.
    pub fn leg(&self, leg: usize) -> (f32, f32) {
        let Some(&(sine, lift)) = self.from.get(leg) else {
            return (0.0, 0.0);
        };
        let Some(&turn) = self.turn.get(leg).filter(|&&turn| turn != usize::MAX) else {
            return (sine, lift);
        };
        let through = ((self.since - turn as f32 * self.step()) / self.step()).clamp(0.0, 1.0);
        if through <= 0.0 {
            return (sine, lift);
        }
        let eased = (1.0 - (PI * through).cos()) / 2.0;
        // Up as it goes (a lifted foot coming down only at the end), then down.
        let up = (PI * through).sin().max(lift * (1.0 - through));
        (sine * (1.0 - eased), up)
    }
}

#[cfg(test)]
mod tests;
