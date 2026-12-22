//! Holding `unix_now` still in a test, so what goes by real time (things
//! lying on the ground) can be compared exactly, or made to wait for years.
//! For the test's own thread alone, as others run beside it.

use std::cell::Cell;

thread_local! {
    static HELD: Cell<Option<i64>> = const { Cell::new(None) };
}

/// The clock held, until this is dropped.
pub(crate) struct HeldClock;

impl HeldClock {
    /// Holds it at `seconds` since 1970.
    pub fn at(seconds: i64) -> Self {
        HELD.set(Some(seconds));
        Self
    }

    /// Moves it on by `seconds`, still held.
    pub fn pass(&self, seconds: i64) {
        HELD.set(HELD.get().map(|held| held + seconds));
    }
}

impl Drop for HeldClock {
    fn drop(&mut self) {
        HELD.set(None);
    }
}

pub(super) fn held_now() -> Option<i64> {
    HELD.get()
}
