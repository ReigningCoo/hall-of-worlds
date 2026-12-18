//! The panel's two grids, as a bench's are drawn (`widgets::StockGrid`):
//! their nodes once built, things let go on them or taken off them, drawing
//! them again, green where something held would land, and what is in them
//! only to look at while the panel can't change them. What letting go asks
//! of the server is `inventory`'s (`hold_items/theirs.rs`).

use bevy::prelude::*;
use bevy::ui::UiGlobalTransform;
use shared::id::Id;

use super::state::SheetPanel;
use crate::common::companions::TheirGear;
use crate::common::{GaveItem, HeldOverGifts, HeldStock, StockCell, TookItem};
use crate::dom::GridShown;
use crate::inventory::Carried;
use crate::widgets::{StockGridNode, StockOf, UiId, show_stock_aim};

/// Gives each grid, once built, to the open panel.
pub(super) fn bind_grids(new: Query<(Entity, &UiId), Added<UiId>>, mut panel: ResMut<SheetPanel>) {
    for (entity, id) in &new {
        let with = match id.parts() {
            ("companion_sheet", "worn") => TheirGear::worn_id(),
            ("companion_sheet", "pack") => TheirGear::pack_id(),
            _ => continue,
        };
        if let Some((grid, node)) = panel.0.as_mut().and_then(|open| open.grid(with)) {
            *node = Some(entity);
            grid.changed = true;
        }
    }
}

/// Notes where things given were let go, and takes away those taken.
pub(super) fn note_gifts(
    mut gave: MessageReader<GaveItem>,
    mut took: MessageReader<TookItem>,
    nodes: Query<(&StockGridNode, &ComputedNode, &UiGlobalTransform)>,
    mut panel: ResMut<SheetPanel>,
) {
    let Some(open) = &mut panel.0 else {
        gave.clear();
        took.clear();
        return;
    };
    for GaveItem(gift) in gave.read() {
        let node = nodes.iter().find(|(node, ..)| node.0 == gift.to);
        if let (Some((grid, _)), Some((_, node, transform))) = (open.grid(gift.to), node) {
            grid.gave(gift, node, transform);
        }
    }
    for took in took.read() {
        if let Some((grid, _)) = open.grid(took.with) {
            grid.took(took.item);
        }
    }
}

/// Draws the grids again when what is in them changes, or something is
/// picked up from them or put back, or they may now be changed or not.
pub(super) fn draw_grids(
    held: Res<HeldStock>,
    their: Res<TheirGear>,
    mut panel: ResMut<SheetPanel>,
    mut commands: Commands,
    mut drawn_without: Local<Option<Id>>,
) {
    let picked_up = *drawn_without != held.0;
    *drawn_without = held.0;
    let Some(open) = &mut panel.0 else {
        return;
    };
    for (grid, node) in &mut open.grids {
        if let Some(node) = *node
            && (grid.changed || picked_up || their.is_changed())
        {
            grid.changed = false;
            grid.show(&mut commands, node, held.0);
        }
    }
}

/// What is in them stays put while they may not be changed.
pub(super) fn keep_still(
    their: Res<TheirGear>,
    mut cells: Query<&mut StockCell, Added<StockCell>>,
) {
    for mut cell in &mut cells {
        if TheirGear::place_of(cell.with).is_some() && !their.editable {
            cell.stays = true;
        }
    }
}

/// Green where something held would land.
pub(super) fn show_gift_aim(
    held: Res<HeldOverGifts>,
    carried: Res<Carried>,
    panel: Res<SheetPanel>,
    nodes: Query<(&StockGridNode, &ComputedNode, &UiGlobalTransform)>,
    mut shown: Query<(&StockOf, &mut GridShown)>,
) {
    let Some(open) = &panel.0 else {
        return;
    };
    for (grid, _) in &open.grids {
        let with = grid.with;
        let aim = held.0.filter(|gift| gift.to == with).and_then(|gift| {
            let (_, node, transform) = nodes.iter().find(|(node, ..)| node.0 == with)?;
            grid.aim(&gift, carried.0.find(gift.item), node, transform)
        });
        let ours = shown.iter_mut().filter(|(of, _)| of.0 == with);
        show_stock_aim(ours, aim);
    }
}
