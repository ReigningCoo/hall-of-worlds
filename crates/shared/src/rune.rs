//! Runes as knowledge: which of the 32 a character knows (`KnownRunes`),
//! each a hidden skill, how gates crossed as they recover teach them, and the
//! 8-rune key to what lies beyond the Hall (`BeyondKey`), the same for
//! everyone on a server.
//!
//! A rune is its index in `hall::RUNES`, as in a `hall::GateCode`. See
//! `docs/context/shared/rune.md`.

mod beyond;
mod known;
mod learning;
mod tries;

pub use beyond::{BEYOND_LENGTH, BeyondKey, TriedKey};
pub use known::KnownRunes;
pub use learning::{KNOWN_PERCENT, learn_from_gate, skill_of, teach};
pub use tries::{TRIES, TRY_EVERY, try_key};

#[cfg(test)]
mod tests;
