//! A companion's Character panel while open: one at a time.

use bevy::prelude::*;
use shared::companion::CompanionSheet;
use shared::id::Id;

use crate::common::companions::TheirGear;
use crate::widgets::StockGrid;

/// The panel open, if any.
#[derive(Resource, Default)]
pub(in crate::companions) struct SheetPanel(pub(super) Option<OpenSheet>);

pub(in crate::companions) struct OpenSheet {
    pub(super) who: Id,
    pub(super) document: Entity,
    /// What the server last told of it.
    pub(super) sheet: Option<CompanionSheet>,
    /// What it wears and its pack, with their nodes once built.
    pub(super) grids: [(StockGrid, Option<Entity>); 2],
    /// Something changed: write the pages again.
    pub(super) dirty: bool,
}

impl OpenSheet {
    pub(super) fn new(who: Id, document: Entity) -> Self {
        let columns = super::markup::COLUMNS;
        Self {
            who,
            document,
            sheet: None,
            grids: [
                (StockGrid::new(TheirGear::worn_id(), columns, &[]), None),
                (StockGrid::new(TheirGear::pack_id(), columns, &[]), None),
            ],
            dirty: true,
        }
    }

    /// Its grid going by `with`.
    pub(super) fn grid(&mut self, with: Id) -> Option<&mut (StockGrid, Option<Entity>)> {
        self.grids.iter_mut().find(|(grid, _)| grid.with == with)
    }
}
