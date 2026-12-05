//! Smithing's tools' rows of the table of kinds (`def.rs`, smithing plan
//! PR 1): what each `smithing::Step` uses. The Anvil, Slack Tub and
//! Grindstone are put on a Forge (`crafting_bench::FORGE_TOOLS`); the rest
//! are carried. The hammer is blunt weapons' (`smithing::is_smiths_hammer`).
//! Weights first guesses.

use super::item_def::plain;
use super::{ItemDef, ItemKind, Shape};

impl ItemKind {
    /// Whether it is one of Smithing's tools.
    pub(crate) const fn is_smithing_tool(self) -> bool {
        matches!(
            self,
            Self::Anvil
                | Self::SmallAnvil
                | Self::SlackTub
                | Self::Grindstone
                | Self::Tongs
                | Self::SwageBlock
                | Self::Stakes
                | Self::DrawPlate
                | Self::MailPliers
                | Self::Files
                | Self::Vise
                | Self::SmithsCrucible
                | Self::Moulds
        )
    }

    pub(super) const fn smithing_def(self) -> ItemDef {
        match self {
            // A London-pattern anvil of wrought iron faced with steel.
            Self::Anvil => plain("Anvil", 100_000, Shape::rectangle(3, 2)),
            // A stake anvil small enough to carry.
            Self::SmallAnvil => plain("Small Anvil", 6_000, Shape::rectangle(2, 1)),
            // A wooden tub for quenching, carried empty.
            Self::SlackTub => plain("Slack Tub", 12_000, Shape::rectangle(2, 2)),
            // A sandstone wheel on a wooden frame.
            Self::Grindstone => plain("Grindstone", 40_000, Shape::rectangle(2, 2)),
            Self::Tongs => plain("Tongs", 1_200, Shape::rectangle(1, 3)),
            // A cast iron block of shaped hollows, with its fullers.
            Self::SwageBlock => plain("Swage Block", 25_000, Shape::rectangle(2, 2)),
            // A set of shaped stakes with raising hammers.
            Self::Stakes => plain("Stakes", 5_000, Shape::rectangle(2, 2)),
            // An iron plate of tapering holes, with a mandrel.
            Self::DrawPlate => plain("Draw Plate", 900, Shape::rectangle(1, 2)),
            // Pliers and a rivet set.
            Self::MailPliers => plain("Mail Pliers", 400, Shape::rectangle(1, 1)),
            // Files of several cuts and polishing stones.
            Self::Files => plain("Files", 800, Shape::rectangle(1, 2)),
            // A bench vise with its fitting tools.
            Self::Vise => plain("Vise", 10_000, Shape::rectangle(2, 1)),
            // A clay crucible with its lid, for metal.
            Self::SmithsCrucible => plain("Crucible", 1_500, Shape::rectangle(1, 1)),
            // Stone and clay moulds for casting.
            _ => plain("Moulds", 3_000, Shape::rectangle(2, 1)),
        }
    }
}
