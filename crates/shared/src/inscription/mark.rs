//! What is written, mark by mark.

use serde::{Deserialize, Serialize};

/// The most times one set of runes may be written in an inscription: once,
/// and 4 repeats (owner).
pub const MOST_SETS: usize = 5;

/// One mark of an inscription, as written. Sent by clients, so a `Rune` may
/// be anything: `read` finds those that are none.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Mark {
    /// A rune, as its index in `hall::RUNES`.
    Rune(u8),
    /// A single space, drawn as a dot.
    Space,
    /// A double space, drawn as a double dot, before the same set again.
    DoubleSpace,
}
