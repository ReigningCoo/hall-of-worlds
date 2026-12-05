//! Plain tools' rows of the table of kinds (`def.rs`): cooking's kitchen
//! tools (`kitchen_def.rs`), woodworking tools (`woodwork_def.rs`),
//! smithing tools (`smithing_def.rs`), leatherwork's tools and parts
//! (`leather_def.rs`), tailoring's (`tailor_def.rs`), jewellery's
//! (`jewellery_def.rs`), glassblowing's (`glassblowing_def.rs`) and
//! pottery's (`pottery_def.rs`), each one row.

use super::{ItemDef, ItemKind};

impl ItemKind {
    /// Whether it is a plain kitchen, woodworking, smithing or leatherwork
    /// tool.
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
                | Self::Whetstone
        ) || self.is_smithing_tool()
            || self.is_leather_tool()
            || self.is_tailor_tool()
            || self.is_jewellery_tool()
            || self.is_glassblowing_tool()
            || self.is_pottery_tool()
    }

    /// Whether its row is from this file's tables: tools, furniture, parts.
    pub(super) const fn has_tool_row(self) -> bool {
        self.is_plain_tool() || self.is_furniture() || self.is_part() || self.is_lace()
    }

    /// Its row, from the kitchen's, woodwork's, furniture's or parts' table.
    pub(super) const fn tool_def(self) -> ItemDef {
        match self {
            _ if self.is_furniture() => self.furniture_def(),
            _ if self.is_part() => self.part_def(), // `part_def.rs`
            Self::Pan | Self::Bowl | Self::Sieve => self.kitchen_def(),
            // A fine sandstone hone, carried to sharpen edges (durability plan PR 5).
            Self::Whetstone => {
                super::item_def::plain("Whetstone", 300, super::Shape::rectangle(1, 1))
            }
            _ if self.is_smithing_tool() => self.smithing_def(),
            _ if self.is_leather_tool() || self.is_lace() => self.leather_def(), // `leather_def.rs`
            _ if self.is_tailor_tool() => self.tailor_def(),                     // `tailor_def.rs`
            _ if self.is_jewellery_tool() => self.jewellery_def(), // `jewellery_def.rs`
            _ if self.is_glassblowing_tool() => self.glassblowing_def(),
            _ if self.is_pottery_tool() => self.pottery_def(),
            _ => self.woodwork_def(),
        }
    }
}
