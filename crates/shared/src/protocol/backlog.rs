//! How much waits in a queue of messages, so that whoever fills it can stop.

use std::sync::atomic::{AtomicUsize, Ordering};

/// The room a message takes beside its bytes, about.
const PER_MESSAGE: usize = 64;

/// How much waits in a queue of messages: their bytes, and a little for each
/// (a queue of tiny ones takes room too).
#[derive(Debug, Default)]
pub struct Backlog(AtomicUsize);

impl Backlog {
    /// A message of this many bytes joins: how much waits with it.
    pub fn add(&self, bytes: usize) -> usize {
        let room = bytes + PER_MESSAGE;
        self.0.fetch_add(room, Ordering::Relaxed) + room
    }

    /// A message of this many bytes has been taken.
    pub fn take(&self, bytes: usize) {
        self.0.fetch_sub(bytes + PER_MESSAGE, Ordering::Relaxed);
    }

    /// How much waits now.
    pub fn room(&self) -> usize {
        self.0.load(Ordering::Relaxed)
    }
}
