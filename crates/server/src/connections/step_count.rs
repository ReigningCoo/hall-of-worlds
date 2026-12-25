//! Counting a player's steps, moves and teleports.

/// Which of a client's steps, moves and teleports have been dealt with, and
/// how many it has sent.
#[derive(Default)]
pub(super) struct StepCount {
    /// The last one dealt with this tick, by the client's number.
    pub(super) last: Option<u32>,
    /// The last one dealt with on this map, for Air's `Position` (0: none).
    pub(super) done: u32,
    /// How many it has sent on this connection, by the server's own count.
    sent: u32,
}

impl StepCount {
    /// The one with this number is dealt with: taken, refused or dropped.
    pub(super) fn dealt_with(&mut self, number: u32) {
        self.last = Some(number);
        self.done = number;
    }

    /// Another was sent: how many that makes.
    pub(super) fn count_sent(&mut self) -> u32 {
        self.sent = self.sent.wrapping_add(1);
        self.sent
    }

    /// On another map none has been dealt with yet; the count goes on.
    pub(super) fn on_new_map(&mut self) {
        self.last = None;
        self.done = 0;
    }
}
