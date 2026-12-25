//! The panel's state: whether it is open, the tab chosen, the item chosen,
//! what the rows and the details last showed, and a repair asked for and
//! not yet answered.

use bevy::prelude::*;
use shared::id::Id;

use super::details::Details;
use super::rows::Row;

/// The four tabs, in order (owner's).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Tab {
    #[default]
    Everything,
    Wearing,
    Carrying,
    /// Bench tools and what lies in reach.
    Nearby,
}

impl Tab {
    pub(super) const ALL: [Self; 4] = [
        Self::Everything,
        Self::Wearing,
        Self::Carrying,
        Self::Nearby,
    ];
}

/// How long to wait for the server to start a repair asked for, in seconds.
pub(super) const ASK_WAIT: f64 = 2.0;

#[derive(Resource, Default)]
pub(super) struct RepairPanel {
    pub(super) document: Option<Entity>,
    pub(super) tab: Tab,
    pub(super) chosen: Option<Id>,
    /// What the rows show.
    pub(super) rows: Vec<Row>,
    /// The rows are to be drawn again (the tab changed, or just opened).
    pub(super) redraw: bool,
    /// The item the rows show pressed in.
    pub(super) marked: Option<Id>,
    /// What the details show.
    pub(super) details: Option<Details>,
    /// A repair asked for: waiting for the server until this time, or while
    /// it winds up (`busy`).
    pub(super) asked_until: f64,
    pub(super) busy: bool,
}

impl crate::connection::KeepsPanel for RepairPanel {
    fn document(&self) -> Option<Entity> {
        self.document
    }
}

impl RepairPanel {
    /// Whether a repair is under way or awaited.
    pub(super) fn waiting(&self, now: f64) -> bool {
        self.busy || now < self.asked_until
    }

    /// Forgets everything shown, for the next opening.
    pub(super) fn closed(&mut self) {
        self.document = None;
        self.rows.clear();
        self.details = None;
    }
}
