//! Item Pictures' Smithing page (smithing plan PR 10): Smithing's tools,
//! then each blank in a few metals.

use bevy::prelude::*;
use shared::item::ItemKind;
use shared::material::Material;
use shared::smithing::Blank;

use super::Shown;
use super::armour::spawn_row;
use crate::item_art::{BlankLook, Look};

/// What the Smithing page shows in one picture.
#[derive(Clone, Copy, Debug)]
pub(in crate::debug_menu) enum SmithShown {
    Tool(ItemKind),
    /// A blank of this metal, taking these cells.
    Blank(Blank, Material, (u8, u8)),
}

impl SmithShown {
    pub(super) fn look(self) -> Look {
        match self {
            Self::Tool(kind) => Look::Tool(kind),
            Self::Blank(blank, metal, cells) => Look::Blank(BlankLook {
                blank,
                metal,
                cells,
            }),
        }
    }
}

/// The metals each blank is shown in.
const METALS: [Material; 4] = [
    Material::Iron,
    Material::Steel,
    Material::Bronze,
    Material::Copper,
];

/// Smithing's tools, in the order of their steps.
const TOOLS: [ItemKind; 13] = [
    ItemKind::Anvil,
    ItemKind::SmallAnvil,
    ItemKind::Tongs,
    ItemKind::SwageBlock,
    ItemKind::Stakes,
    ItemKind::DrawPlate,
    ItemKind::MailPliers,
    ItemKind::SlackTub,
    ItemKind::Grindstone,
    ItemKind::Files,
    ItemKind::Vise,
    ItemKind::SmithsCrucible,
    ItemKind::Moulds,
];

/// The cells a blank is shown in: a blade's and a bar's long, the rest
/// square.
fn cells(blank: Blank) -> (u8, u8) {
    match blank {
        Blank::Blade => (1, 4),
        Blank::Bar => (1, 2),
        _ => (2, 2),
    }
}

/// The rows of the Smithing page.
pub(super) fn spawn_smithing_rows(grid: &mut ChildSpawnerCommands) {
    spawn_row(
        grid,
        "Tools",
        TOOLS
            .into_iter()
            .map(|kind| Shown::Smithing(SmithShown::Tool(kind))),
    );
    for blank in Blank::ALL {
        let label = format!("{} blank", blank.word());
        let pieces = METALS
            .into_iter()
            .map(move |metal| Shown::Smithing(SmithShown::Blank(blank, metal, cells(blank))));
        spawn_row(grid, &label, pieces);
    }
}
