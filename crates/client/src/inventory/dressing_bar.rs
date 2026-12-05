//! Changing clothes shown: how long the player's putting on or taking off
//! keeps them waiting, as a "Changing clothes" progress bar (`progress`) while
//! it is a second or more. Changes made while waiting add on to it, as the
//! energy they cost does.

use bevy::prelude::*;
use shared::energy::ACTION_TICKS_PER_SECOND;

use crate::common::{Dressing, PlayerSpeed, ProgressAsk, ProgressFill};

/// The bar's key and words.
const KEY: &str = "dressing";
const TEXT: &str = "Changing clothes";
/// Waits at least this long, in seconds, get a bar.
const LONG: f64 = 1.0;

/// When the wait for changing clothes began and ends, in `Time` seconds.
#[derive(Resource, Default)]
pub(super) struct DressingWait {
    started: f64,
    ends: f64,
}

impl DressingWait {
    /// Adds a change costing `seconds` at `now`: a new wait, or more of one.
    pub(super) fn add(&mut self, seconds: f64, now: f64) {
        if self.ends <= now {
            (self.started, self.ends) = (now, now);
        }
        self.ends += seconds;
    }

    /// The bar to show, if the wait is long enough for one.
    pub(super) fn bar(&self) -> Option<ProgressFill> {
        (self.ends - self.started >= LONG).then_some(ProgressFill::Timed {
            started: self.started,
            ends: self.ends,
        })
    }
}

pub(super) fn take_dressing(
    mut dressing: MessageReader<Dressing>,
    speed: Option<Res<PlayerSpeed>>,
    time: Res<Time>,
    mut wait: ResMut<DressingWait>,
    mut progress: MessageWriter<ProgressAsk>,
) {
    let per_second = speed.map_or(1, |speed| speed.0.max(1)) as f64 * ACTION_TICKS_PER_SECOND;
    let now = time.elapsed_secs_f64();
    let mut changed = false;
    for &Dressing(cost) in dressing.read() {
        if cost > 0 {
            wait.add(cost as f64 / per_second, now);
            changed = true;
        }
    }
    // The bar finishes by itself once full.
    if let Some(fill) = wait.bar().filter(|_| changed) {
        progress.write(ProgressAsk::open(KEY, TEXT, fill));
    }
}

#[cfg(test)]
mod tests;
