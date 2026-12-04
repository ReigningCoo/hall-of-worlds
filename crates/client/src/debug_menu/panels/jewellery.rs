//! Item Pictures' Jewellery page (jewellery plan PR 5): Jewellery's own
//! tools, then each blank in a few metals.

use bevy::prelude::*;
use shared::item::ItemKind;
use shared::jewellery::Blank;
use shared::material::Material;

use super::Shown;
use super::armour::spawn_row;
use crate::item_art::{JewelBlankLook, Look};

/// What the Jewellery page shows in one picture.
#[derive(Clone, Copy, Debug)]
pub(in crate::debug_menu) enum JewelShown {
    Tool(ItemKind),
    /// A blank of this metal.
    Blank(Blank, Material),
}

impl JewelShown {
    pub(super) fn look(self) -> Look {
        match self {
            Self::Tool(kind) => Look::Tool(kind),
            Self::Blank(blank, metal) => {
                let shape = blank.becomes().def().shape;
                Look::JewelBlank(JewelBlankLook {
                    blank,
                    metal,
                    cells: (shape.width, shape.height),
                })
            }
        }
    }
}

/// The metals each blank is shown in.
const METALS: [Material; 4] = [
    Material::Gold,
    Material::Silver,
    Material::Copper,
    Material::Bronze,
];

/// Jewellery's own tools; the Crucible and Draw Plate are on Smithing's page.
const TOOLS: [ItemKind; 5] = [
    ItemKind::JewellersHammer,
    ItemKind::Pliers,
    ItemKind::Blowpipe,
    ItemKind::Graver,
    ItemKind::Burnisher,
];

/// The rows of the Jewellery page.
pub(super) fn spawn_jewellery_rows(grid: &mut ChildSpawnerCommands) {
    spawn_row(
        grid,
        "Tools",
        TOOLS
            .into_iter()
            .map(|kind| Shown::Jewellery(JewelShown::Tool(kind))),
    );
    for blank in Blank::ALL {
        let pieces = METALS
            .into_iter()
            .map(move |metal| Shown::Jewellery(JewelShown::Blank(blank, metal)));
        spawn_row(grid, blank.word(), pieces);
    }
}
