//! When a race is out and about (Bestiary plan PR 18): bats and owls by night,
//! everyone else whenever. Out of its hours it roosts: it keeps still (a flyer
//! landed), notices only someone close, and goes for nothing on the ground
//! (the server's `entities/roost.rs`).

use serde::{Deserialize, Serialize};

/// When a race is awake.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Active {
    /// Day and night alike.
    #[default]
    Always,
    /// While any sun is up.
    Day,
    /// While no sun is up: bats, owls.
    Night,
}

impl Active {
    /// Whether it is asleep now, by whether any sun is up.
    pub fn asleep(self, daytime: bool) -> bool {
        match self {
            Active::Always => false,
            Active::Day => !daytime,
            Active::Night => daytime,
        }
    }
}

/// How close someone must come to rouse a roosting creature, in cells. First
/// guess.
pub const ROUSED_WITHIN: i64 = 2;
