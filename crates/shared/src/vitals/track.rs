//! One of Health or Mana: how much there is, and refilling.

use serde::{Deserialize, Serialize};

use super::course::course;
use super::points::{PER_POINT, Points};

/// How much of one there is, and its practice. Refills in a straight line,
/// empty to full in `Limits::refill` (`REFILL_TICKS`), from the tick `since`. Kept in thousandths
/// (`Points`); the most is in whole points.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "TrackSave", into = "TrackSave")]
pub struct Track {
    /// How much there was at `since`, in thousandths: `u32::MAX` is full,
    /// whatever the most.
    value: u32,
    /// The action tick it refills from: when it was last settled, or later
    /// while in combat.
    since: u64,
    /// The action tick `value` is at: when it was last settled. Draining
    /// (poison) runs from here, even while waiting to refill.
    settled: u64,
    /// Practice gained by using it, which raises its most, in thousandths.
    pub practice: u32,
    /// Practice gained in the current hour of playtime, in thousandths.
    pub(super) this_hour: u32,
}

impl Default for Track {
    fn default() -> Self {
        Self {
            value: u32::MAX,
            since: 0,
            settled: 0,
            practice: 0,
            this_hour: 0,
        }
    }
}

/// How a `Track` is saved and sent. Saves from before thousandths have no
/// `milli`, and their whole points are turned into thousandths on reading.
#[derive(Serialize, Deserialize)]
struct TrackSave {
    value: u32,
    since: u64,
    practice: u32,
    this_hour: u32,
    #[serde(default)]
    milli: bool,
    /// Missing from saves before draining: `since` then, as nothing drained.
    #[serde(default)]
    settled: Option<u64>,
}

impl From<TrackSave> for Track {
    fn from(save: TrackSave) -> Self {
        let scale = |value: u32| {
            if save.milli {
                value
            } else {
                value.saturating_mul(PER_POINT)
            }
        };
        Self {
            // Full stays full.
            value: if save.value == u32::MAX {
                u32::MAX
            } else {
                scale(save.value)
            },
            since: save.since,
            settled: save.settled.unwrap_or(save.since),
            practice: scale(save.practice),
            this_hour: scale(save.this_hour),
        }
    }
}

impl From<Track> for TrackSave {
    fn from(track: Track) -> Self {
        Self {
            value: track.value,
            since: track.since,
            practice: track.practice,
            this_hour: track.this_hour,
            milli: true,
            settled: Some(track.settled),
        }
    }
}

/// How one comes back: refilling from nothing to `most` (whole points) in
/// `refill` ticks, and `restore` thousandths of a point a second on top while
/// refilling, until the tick `until` (or for good). `drain` thousandths a
/// second are taken all the while until then, never below 1 point (poison).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rate {
    pub most: u32,
    pub refill: u64,
    pub restore: u32,
    pub drain: u32,
    pub until: Option<u64>,
    /// Draining can take it to 0 (a deadly poison), not only to 1 point.
    pub deadly: bool,
}

/// What a client is told of one at a moment: it refills it itself from there
/// with `after`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct VitalNow {
    pub value: Points,
    /// In whole points.
    pub most: u32,
    /// Action ticks from now until it starts refilling.
    pub refills_in: u32,
    /// Action ticks to refill from nothing to full (`Limits::refill`).
    pub refill: u32,
    /// Thousandths of a point a second bonuses give back on top while refilling
    /// (`Limits::restore`).
    pub restore: u32,
    /// Action ticks from now until that stops (`u32::MAX` for good), and
    /// draining with it.
    pub restore_ends_in: u32,
    /// Thousandths of a point a second taken away (poison), waiting or not,
    /// never below 1 point (`Rate::drain`).
    pub drain: u32,
    /// Draining can take it to 0 (`Rate::deadly`).
    #[serde(default)]
    pub deadly: bool,
}

impl VitalNow {
    /// How much there is this many action ticks after it was told.
    pub fn after(self, ticks: u64) -> Points {
        let rate = Rate {
            most: self.most,
            refill: self.refill.into(),
            restore: self.restore,
            drain: self.drain,
            until: None,
            deadly: self.deadly,
        };
        let stop = match self.restore_ends_in {
            u32::MAX => u64::MAX,
            ends_in => ends_in.into(),
        };
        course(self.value, rate, self.refills_in.into(), stop, ticks)
    }
}

/// `value` out of `most` (whole points) after refilling for this many action
/// ticks, at `refill` ticks from nothing to full.
pub fn refilled(value: Points, most: u32, refill: u64, ticks: u64) -> Points {
    let most = u64::from(most) * u64::from(PER_POINT);
    let value = u64::from(value.milli()).min(most);
    let gained = ticks.saturating_mul(most) / refill.max(1);
    Points(value.saturating_add(gained).min(most) as u32)
}

impl Track {
    /// How much there is at this tick, coming back at `rate`.
    pub fn at(&self, rate: Rate, now: u64) -> Points {
        let after = |tick: u64| tick.saturating_sub(self.settled);
        let stop = rate.until.map_or(u64::MAX, after);
        course(
            Points(self.value),
            rate,
            after(self.since),
            stop,
            after(now),
        )
    }

    /// What a client is told of it at this tick.
    pub fn told(&self, rate: Rate, now: u64) -> VitalNow {
        let ticks = |tick: u64| tick.saturating_sub(now).min(u32::MAX.into()) as u32;
        VitalNow {
            value: self.at(rate, now),
            most: rate.most,
            refills_in: ticks(self.since),
            refill: rate.refill.min(u32::MAX.into()) as u32,
            restore: rate.restore,
            restore_ends_in: rate.until.map_or(u32::MAX, ticks),
            drain: rate.drain,
            deadly: rate.deadly,
        }
    }

    /// Fixes it at what it is now; a wait for refilling stays. Full stays
    /// full, whatever the most comes to be. A most of 0 (Mana under heavy
    /// armour) keeps the value as it was, to come back with the most.
    pub(super) fn settle(&mut self, rate: Rate, now: u64) {
        if rate.most > 0 {
            let value = self.at(rate, now);
            self.value = if value >= Points::whole(rate.most) {
                u32::MAX
            } else {
                value.milli()
            };
        }
        self.since = self.since.max(now);
        self.settled = self.settled.max(now);
    }

    /// Itself as it stands, `away` ticks later: the time between hasn't
    /// counted, for refilling or draining.
    pub(crate) fn put_off(self, away: u64) -> Self {
        Self {
            since: self.since + away,
            settled: self.settled + away,
            ..self
        }
    }

    /// Keeps its share (settled first) as its most goes from `old` to `new`,
    /// rounding down. Full stays full, and to or from a most of 0 it stays as
    /// it was (`settle`).
    pub(crate) fn rescale(&mut self, old: u32, new: u32) {
        if self.value == u32::MAX || old == 0 || new == 0 {
            return;
        }
        let value = u64::from(self.value.min(Points::whole(old).milli()));
        self.value = (value * u64::from(new) / u64::from(old)) as u32;
    }

    /// Takes this much away (settled first) out of `most`, never below 0. With
    /// a most of 0 there is nothing to take, and what is kept for when the most
    /// comes back (`settle`) stays.
    pub(super) fn take(&mut self, amount: Points, most: u32) {
        if most == 0 {
            return;
        }
        self.value = self
            .value
            .min(Points::whole(most).milli())
            .saturating_sub(amount.milli());
    }

    /// Adds this much (settled first) out of `most`: full at the most, and
    /// what is beyond it lost. With a most of 0 all of it is lost.
    pub(super) fn give(&mut self, amount: Points, most: u32) {
        if most == 0 {
            return;
        }
        let most = Points::whole(most).milli();
        let value = self.value.min(most).saturating_add(amount.milli());
        self.value = if value >= most { u32::MAX } else { value };
    }

    /// No refilling before this tick.
    pub(super) fn calm_from(&mut self, tick: u64) {
        self.since = self.since.max(tick);
    }

    /// Whether it is still waiting to refill at this tick.
    pub(super) fn waiting(&self, now: u64) -> bool {
        self.since > now
    }
}
