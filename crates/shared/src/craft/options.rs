//! Options belong to tools (owner): which tool decides which option of a
//! `RollRequest`, a table each craft fills (a forge's hammer the blade's
//! shape, a quench its temper). A draft's option is kept only when the tool
//! deciding it was used in the process; the rest are rolled at finishing.

use crate::item::ItemKind;
use crate::item_form::{Field, RollRequest};

/// One row: `tool` decides `field` of the kinds in `kinds` (every kind when
/// empty).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Decides {
    pub tool: ItemKind,
    pub field: Field,
    pub kinds: &'static [ItemKind],
}

impl Decides {
    fn covers(&self, kind: ItemKind, field: Field) -> bool {
        self.field == field && (self.kinds.is_empty() || self.kinds.contains(&kind))
    }
}

/// A craft's table, its rows in order: the first row covering a kind and an
/// option is the one that counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OptionTable(pub &'static [Decides]);

impl OptionTable {
    /// The tool that decides `field` for `kind`, if the craft has one.
    pub fn tool_for(&self, kind: ItemKind, field: Field) -> Option<ItemKind> {
        (self.0.iter())
            .find(|row| row.covers(kind, field))
            .map(|row| row.tool)
    }

    /// The options of `kind` the tool decides.
    pub fn decided_by(&self, kind: ItemKind, tool: ItemKind) -> Vec<Field> {
        let mut fields: Vec<Field> = (self.0.iter())
            .filter(|row| row.tool == tool && (row.kinds.is_empty() || row.kinds.contains(&kind)))
            .map(|row| row.field)
            .filter(|&field| self.tool_for(kind, field) == Some(tool))
            .collect();
        fields.dedup();
        fields
    }

    /// `asked` with only the options whose deciding tool is among `used`:
    /// every other option is rolled when finishing.
    pub fn kept(&self, kind: ItemKind, asked: RollRequest, used: &[ItemKind]) -> RollRequest {
        (asked.asked().into_iter()).fold(asked, |request, field| match self.tool_for(kind, field) {
            Some(tool) if used.contains(&tool) => request,
            _ => request.without(field),
        })
    }
}
