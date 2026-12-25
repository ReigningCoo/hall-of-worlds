//! Noticing that the server has gone silent. It answers a ping every second
//! from its network code, however busy its game is, so nothing at all for
//! `SILENT_AFTER` means the way to it is gone, or it is.

use std::time::Duration;

use bevy::platform::time::Instant;

/// How long without a word from the server before giving the connection up (it
/// is then tried again): as long as the server gives a client.
pub(super) const SILENT_AFTER: Duration = Duration::from_secs(30);

/// Not looked at for this long, this side was held up itself (the computer
/// asleep, a browser's page hidden).
const HELD_UP: Duration = Duration::from_secs(2);

/// How long it has been since the server was heard.
pub(super) struct Silence {
    limit: Duration,
    heard: Instant,
    looked: Instant,
}

impl Silence {
    pub fn new(limit: Duration) -> Self {
        let now = Instant::now();
        Self {
            limit,
            heard: now,
            looked: now,
        }
    }

    /// Something came.
    pub fn heard(&mut self) {
        self.heard = Instant::now();
    }

    /// Whether nothing has come for too long. Ask often, with nothing left to
    /// read: time this side wasn't asking doesn't count.
    pub fn is_too_long(&mut self) -> bool {
        self.too_long_at(Instant::now())
    }

    fn too_long_at(&mut self, now: Instant) -> bool {
        if now.duration_since(self.looked) > HELD_UP {
            self.heard = now;
        }
        self.looked = now;
        now.duration_since(self.heard) >= self.limit
    }
}

#[cfg(test)]
mod tests;
