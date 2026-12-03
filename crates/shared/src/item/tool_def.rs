//! Plain tools' rows of the table of kinds (`def.rs`): cooking's kitchen
//! tools (`kitchen_def.rs`), woodworking tools (`woodwork_def.rs`) and
//! smithing tools (`smithing_def.rs`), each one row with no form.

use super::{ItemDef, ItemKind};

impl ItemKind {
    /// Whether it is a plain kitchen, woodworking or smithing tool.
    pub(super) const fn is_plain_tool(self) -> bool {
        matches!(
            self,
            Self::Pan
                | Self::Bowl
                | Self::Sieve
                | Self::Saw
                | Self::Froe
                | Self::Drawknife
                | Self::Chisel
        ) || self.is_smithing_tool()
    }

    /// Its row, from the kitchen's, woodwork's or furniture's table.
    pub(super) const fn tool_def(self) -> ItemDef {
        match self {
            _ if self.is_furniture() => self.furniture_def(),
            Self::Pan | Self::Bowl | Self::Sieve => self.kitchen_def(),
            _ if self.is_smithing_tool() => self.smithing_def(),
            _ => self.woodwork_def(),
        }
    }
}
