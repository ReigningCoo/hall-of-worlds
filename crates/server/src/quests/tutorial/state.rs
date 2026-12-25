//! `TutorialState`: a playing character's tutorial, as saved, and what their
//! client was last told of it.

use shared::id::Id;
use shared::protocol::Marker;

use crate::storage::TutorialSave;

/// A client's tutorial.
#[derive(Debug, Default)]
pub(crate) struct TutorialState {
    /// Saved with the character.
    pub(crate) saved: TutorialSave,
    /// Whether its client has been told the whole book since joining.
    pub(crate) told: bool,
    /// The markers over the inn's folk last sent (`follow.rs`).
    pub(crate) markers: Vec<(Id, Marker)>,
    /// The cells the maps point to last sent (`dots.rs`).
    pub(crate) dots: Vec<(i64, i64)>,
    /// The way back to the inn last sent (`way_back.rs`).
    pub(crate) way_back: Option<(i64, i64)>,
}

impl TutorialState {
    /// As loaded on joining: nothing told yet.
    pub(crate) fn loaded(saved: TutorialSave) -> Self {
        Self {
            saved: saved.brought_up_to_date(),
            ..Self::default()
        }
    }
}
