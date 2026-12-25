//! Item Pictures' Woodwork page (woodwork plan PR 5): the woodworking tools,
//! then planks by their cut in a few woods, small and large.

use bevy::prelude::*;
use shared::item::ItemKind;
use shared::material::Material;
use shared::stock::Stock;
use shared::woodwork::Blank;

use super::Shown;
use super::armour::spawn_row;
use crate::item_art::{Look, StockLook};

/// What the Woodwork page shows in one picture.
#[derive(Clone, Copy, Debug)]
pub(in crate::debug_menu) enum WoodShown {
    Tool(ItemKind),
    /// A plank of this cut and wood, taking these cells.
    Plank(Blank, Material, (u8, u8)),
}

impl WoodShown {
    pub(super) fn look(self) -> Look {
        match self {
            Self::Tool(kind) => Look::Tool(kind),
            Self::Plank(cut, material, cells) => Look::Stock(StockLook {
                dyed: None,
                contrast: None,
                stock: Stock::Plank,
                material,
                cells,
                cut: Some(cut),
                glass: None,
            }),
        }
    }
}

/// The woods each cut is shown in.
const WOODS: [Material; 4] = [
    Material::Oak,
    Material::Ash,
    Material::Beech,
    Material::Pine,
];

/// The rows of the Woodwork page.
pub(super) fn spawn_woodwork_rows(grid: &mut ChildSpawnerCommands) {
    let tools = [
        ItemKind::Saw,
        ItemKind::Froe,
        ItemKind::Drawknife,
        ItemKind::Chisel,
    ];
    spawn_row(
        grid,
        "Tools",
        tools
            .into_iter()
            .map(|kind| Shown::Woodwork(WoodShown::Tool(kind))),
    );
    for cut in Blank::ALL {
        let label = format!("{cut:?}");
        let pieces = WOODS.into_iter().flat_map(move |wood| {
            [(2, 1), (4, 1)].map(|cells| Shown::Woodwork(WoodShown::Plank(cut, wood, cells)))
        });
        spawn_row(grid, &label, pieces);
    }
}
