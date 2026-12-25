//! What dev tools do with dark gates (endgame).

use serde::{Deserialize, Serialize};

/// `ClientMessage::DevGates`, answered by `ServerMessage::Gates` when it
/// changes something the player can see.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DevGates {
    /// Relight the dark gate of the player's planet, wherever they are on it,
    /// or in the Hall the nearest dark one near them, for everyone.
    Relight,
    /// Every gate on the server is as it would be this many ticks of action
    /// time later. Nothing else moves on.
    Skip { ticks: u32 },
    /// Whether the player's character has won.
    Won(bool),
    /// The character knows every rune, or none.
    Runes(bool),
    /// The Astrolabe answers as if the player, standing at it, had dialled the
    /// key to what lies beyond the Hall. The key is told to nobody.
    DialKey,
}
