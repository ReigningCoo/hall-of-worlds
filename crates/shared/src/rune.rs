//! Runes as knowledge: which of the 32 a character knows (`KnownRunes`),
//! learnt one at a time from the codes of gates crossed as they recover, and
//! the 8-rune key to what lies beyond the Hall (`BeyondKey`), the same for
//! everyone on a server.
//!
//! A rune is its index in `hall::RUNES`, as in a `hall::GateCode`. See
//! `docs/context/shared/rune.md`.

mod beyond;
mod known;
mod tries;

pub use beyond::{BEYOND_LENGTH, BeyondKey, TriedKey};
pub use known::KnownRunes;
pub use tries::{TRIES, TRY_EVERY, try_key};

#[cfg(test)]
mod tests;
