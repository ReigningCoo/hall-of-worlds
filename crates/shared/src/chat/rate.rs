//! How fast chat lines may come: `RATE_LINES` at once, then one more each
//! `RATE_SECONDS / RATE_LINES` seconds (a token bucket in action ticks).

use crate::energy::ACTION_TICKS_PER_SECOND;

/// How many lines may come together.
pub const RATE_LINES: u64 = 5;
/// Over how long `RATE_LINES` may come, in seconds.
pub const RATE_SECONDS: u64 = 5;

/// The action ticks each line takes from the bucket.
const LINE_TICKS: u64 = RATE_SECONDS * ACTION_TICKS_PER_SECOND as u64 / RATE_LINES;
/// The ticks the bucket holds.
const WINDOW_TICKS: u64 = RATE_SECONDS * ACTION_TICKS_PER_SECOND as u64;

/// One speaker's bucket: the tick it will next be empty of lines.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChatRate {
    next: u64,
}

impl ChatRate {
    /// Whether a line may be sent at tick `now`, taking it from the bucket if so.
    pub fn allow(&mut self, now: u64) -> bool {
        let next = self.next.max(now);
        if next - now > WINDOW_TICKS - LINE_TICKS {
            return false;
        }
        self.next = next + LINE_TICKS;
        true
    }
}
