//! Developer tools' Saved Areas (`shared::saved_area`), embedded server only:
//! what a client asks (`ClientMessage::DevSavedArea`) and is told
//! (`ServerMessage::SavedArea`).

use serde::{Deserialize, Serialize};

use crate::site::DevMobs;

/// Asked of the server about Saved Areas.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SavedAreaAsk {
    /// Save the place the player is in as `name` (every level of a site;
    /// `size` is for a square of wilderness, saved areas plan PR 3). An
    /// existing file is saved over only with `overwrite`. Answered with
    /// `SavedAreaNews::Saved`, or `Refused`.
    Save {
        name: String,
        size: u16,
        overwrite: bool,
    },
    /// Load `name` fresh from its file and go into it, with its own mobs
    /// (`DevMobs::Default`), none, or some of a kind instead. Its way out
    /// leads back to where the player was, as a Dev Area's does.
    Enter { name: String, mobs: DevMobs },
    /// Which Saved Areas there are: answered with `SavedAreaNews::List`.
    List,
}

/// Told by the server about Saved Areas.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SavedAreaNews {
    /// The Saved Areas in the folder, by name, each with what is wrong with
    /// it if it can't be loaded (`SavedArea::check`, or a file that doesn't
    /// read), empty when fine.
    List(Vec<(String, Vec<String>)>),
    /// Saved as `name`: its levels, the mobs and the things kept.
    Saved {
        name: String,
        levels: u32,
        mobs: u32,
        things: u32,
    },
    /// What was asked couldn't be done, and why (shown as a notice).
    Refused(String),
}
