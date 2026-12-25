//! Notes for new players (`ServerMessage::Tutorial`): the server decides when
//! one is wanted, the client words and shows it.

use serde::{Deserialize, Serialize};

/// Which note.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tutorial {
    /// A new character's first arrival in The Way Inn (`shared::inn`), told
    /// by Garrick Tailor, the innkeeper, once he has come to them in their
    /// room: what the inn is, that its door opens onto the Hall of Worlds,
    /// and how to come back (off the walkway's edge halfway between two
    /// gates). Its closing is told back (`ClientMessage::TutorialRead`).
    WayInn,
    /// They woke in their bed after dying for the first time: he starts on
    /// his welcome, then catches himself.
    FirstDeath,
    /// After dying again.
    SecondDeath,
    /// After a third time: they know all this, and can come downstairs by
    /// themselves from now on. He doesn't come up after that.
    LaterDeath,
}
