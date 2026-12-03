//! A shield's hollow (shields plan PR 4, owner): the space behind a shield
//! whose design carries darts (the late Roman clipeus's five plumbatae), a
//! small grid of its own taking only throwing darts, as many as it holds.
//! Ranged Attack throws from it when no dart is in hand (`ranged::held`).

use super::ShieldForm;
use crate::item::{ContainerDef, ItemKind};

/// What a hollow takes: throwing darts (plumbatae).
pub const HOLLOW_TAKES: &[ItemKind] = &[ItemKind::ThrowingDart];

/// A hollow's grid: one column, as long as the longest dart (60 cm).
pub const HOLLOW_CELLS: (u8, u8) = (1, 3);

impl ShieldForm {
    /// Its hollow's grid, if its design has one: darts only, at most
    /// `darts` of them (`ContainerDef::most`).
    pub fn hollow(&self) -> Option<ContainerDef> {
        (self.darts > 0).then_some(ContainerDef {
            width: HOLLOW_CELLS.0,
            height: HOLLOW_CELLS.1,
            grows: false,
            max_total: None,
            max_each: None,
            on_belt: false,
            lighter_by: 0,
            only: HOLLOW_TAKES,
            holder: false,
            lighter_by_quality: false,
            most: Some(self.darts),
            hangs: false,
        })
    }
}
