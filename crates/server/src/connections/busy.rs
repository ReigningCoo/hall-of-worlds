//! Something the player is busy at outside abilities (animation plan PR 6):
//! told to them at once, and kept for everyone who sees them
//! (`entities::sync`), so every client acts it out.

use shared::protocol::{Busy, ServerMessage};

use super::Client;

impl Client {
    /// Tells the player they are busy at `busy` for `ticks` action ticks and
    /// keeps it for onlookers: whether the client is still there.
    pub(crate) fn tell_busy(&mut self, busy: Busy, ticks: u32) -> bool {
        self.busy.push((busy, ticks));
        self.link.send(&ServerMessage::Busy(None, busy, ticks))
    }
}
