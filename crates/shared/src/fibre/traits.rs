//! `Ease`: how readily a fibre takes one step of the work.

use serde::{Deserialize, Serialize};

/// How readily a fibre spins, weaves or takes a dye (the research's words: "hard
/// to spin because brittle", "harder to weave", "dyes exceptionally well").
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Ease {
    /// Coarse, brittle or taking little dye: a step harder than usual.
    Hard,
    Fair,
    Easy,
    /// Mohair's and cashmere's dyeing.
    Exceptional,
}
