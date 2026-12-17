//! An escort quest's escortee as a quest hireling (companions plan PR 14):
//! how long it waits patiently to be seen home, and how its morale falls once
//! that is past; what coins given to it count as, as it has no wage.

use super::{Companion, CompanionKind};

/// The day's wage an escortee's gifts are counted against, as it has none of
/// its own (Claude's guess: a Common hireling's).
pub const ESCORT_GIFT_WAGE: u32 = 20;

/// The least time an escortee waits patiently, in seconds of play (Claude's
/// guess: 20 minutes), however near home is.
pub const LEAST_PATIENCE: u64 = 20 * 60;

/// Seconds counted for getting out of the site an escortee is found in, on
/// the way home (Claude's guess).
pub const LEAVING_THE_SITE: u64 = 5 * 60;

/// World map points walked a second at an ordinary pace
/// (`energy::NORMAL_SPEED`).
const POINTS_A_SECOND: u64 = crate::energy::WORLD_POINTS_PER_SECOND as u64;

/// Seconds of play between each fall in an escortee's morale once its
/// patience is past (Claude's guess: 3 minutes).
pub const IMPATIENCE_EVERY: u64 = 3 * 60;

/// What each fall takes off (Claude's guess).
pub const IMPATIENCE_FALL: u8 = 5;

/// How long an escortee found `points` world map points from home waits
/// patiently, in seconds of play: twice the walking time home (out of its
/// site, then over the world map half as fast again as an ordinary pace for
/// rough ground and an unskilled walker), at least `LEAST_PATIENCE`.
pub fn patience(points: u64) -> u64 {
    let over_land = (points * 3 / 2).div_ceil(POINTS_A_SECOND);
    (2 * (LEAVING_THE_SITE + over_land)).max(LEAST_PATIENCE)
}

/// How much an escortee's morale falls as its time with its quester goes
/// from `before` to `after` seconds, with this `patience`: `IMPATIENCE_FALL`
/// for every `IMPATIENCE_EVERY` past its patience crossed (at most all of
/// it).
pub fn impatience_fall(before: u64, after: u64, patience: u64) -> u8 {
    let steps = |seconds: u64| seconds.saturating_sub(patience) / IMPATIENCE_EVERY;
    let crossed = steps(after).saturating_sub(steps(before));
    (crossed * u64::from(IMPATIENCE_FALL)).min(u64::from(super::MORALE_MOST)) as u8
}

impl Companion {
    /// The day's wage gifts to it are counted against: its own, or
    /// `ESCORT_GIFT_WAGE` for an escortee, who has none.
    pub fn gift_wage(&self) -> u32 {
        match self.kind {
            CompanionKind::Escort => ESCORT_GIFT_WAGE,
            _ => self.pay.wage,
        }
    }
}
