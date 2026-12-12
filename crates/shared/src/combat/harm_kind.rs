//! What kind of harm a creature took, for those told of it: the client's
//! floating numbers colour by it (combat feedback plan PR 1).

use serde::{Deserialize, Serialize};

/// What harmed a creature.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HarmKind {
    /// A blow, a kick, a bash or a shot.
    #[default]
    Blow,
    /// A spell.
    Magic,
    /// A poison working on them (a coated wound, a spell's lasting poison).
    Poison,
    /// A bleeding wound (combat feedback plan PR 5).
    Bleed,
}
