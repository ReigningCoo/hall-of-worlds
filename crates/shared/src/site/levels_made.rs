//! How many levels have been generated, for tests of what makes them. Counted
//! only in debug builds, by thread, so tests running side by side don't count
//! each other's.

use std::cell::Cell;

use super::Site;

thread_local! {
    static MADE: Cell<u32> = const { Cell::new(0) };
}

impl Site {
    /// How many levels this thread has generated.
    pub fn levels_made() -> u32 {
        MADE.get()
    }

    /// Counts one more.
    pub(super) fn count_level() {
        MADE.set(MADE.get() + 1);
    }
}
