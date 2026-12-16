//! The Companions panel while open.

use bevy::prelude::*;
use shared::id::Id;

#[derive(Resource, Default)]
pub(super) struct CompanionsPanel {
    pub(super) document: Option<Entity>,
    /// The companions as drawn, by row index.
    pub(super) rows: Vec<Id>,
    /// Just opened: draw it.
    pub(super) dirty: bool,
    /// The companion Dismiss is asking about.
    pub(super) dismissing: Option<Id>,
}

impl CompanionsPanel {
    pub(super) fn is_open(&self) -> bool {
        self.document.is_some()
    }
}
