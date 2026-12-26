//! Where a row of marks stops making sense.

/// Where an inscription breaks: the glow that runs along it dies there. Never
/// told in words (owner).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Break {
    /// The first mark that can't be read. One past the last when a repeat
    /// ends too soon.
    pub at: usize,
    pub why: Why,
}

/// Why it breaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// Nothing is written, or nothing where a set should be.
    Empty,
    /// No such rune.
    NotARune,
    /// A word that has no place there.
    OutOfPlace,
    /// A space, which breaks a sentence.
    Space,
    /// A space in the fourth place: the glow pulses in a way of its own
    /// there, a hint that spaces can do something else (owner).
    FourthSpace,
    /// A repeat that isn't the same as the first set.
    Differs,
    /// More sets than `MOST_SETS`.
    TooManySets,
}
