//! What the Group panel shows while open, and the invite waiting for the
//! player's answer.

use bevy::prelude::*;
use shared::id::Id;

/// A row of the panel's table, by its index: a member or someone invited.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Row {
    Member(Id),
    Invited(Id),
}

/// The Group panel, while open (`document` set).
#[derive(Resource, Default)]
pub(super) struct GroupPanel {
    pub(super) document: Option<Entity>,
    /// The rows as drawn, by index.
    pub(super) rows: Vec<Row>,
    /// Players who can be invited, in the dropdown's order.
    pub(super) invitable: Vec<(Id, String)>,
    /// The one chosen in the dropdown.
    pub(super) chosen: Option<Id>,
    /// The player's own companions as the panel's section draws them, by row.
    pub(super) companion_rows: Vec<Id>,
    /// The group or who can be invited changed: draw it again.
    pub(super) dirty: bool,
}

impl GroupPanel {
    pub(super) fn is_open(&self) -> bool {
        self.document.is_some()
    }
}

/// An invite to a group waiting for the player's answer: who by, and their
/// name.
#[derive(Resource, Default)]
pub(super) struct Asked(pub(super) Option<(Id, String)>);
