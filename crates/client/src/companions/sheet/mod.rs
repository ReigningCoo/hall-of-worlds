//! A companion's Character panel (companions' home plan PR 8): opened on
//! one of the player's own from the menu of choices' Character or the
//! Companions panel's button, with tabs Character, Inventory, Skills and
//! Spells, kept up to date by the server while open (`CompanionNews::Sheet`).
//! Its Inventory's grids hold what it wears and its pack, moved by
//! `inventory`'s holding (`hold_items/theirs.rs`) only in the player's own
//! room at The Way Inn with it there; elsewhere they are only to look at.

use bevy::prelude::*;

mod asks;
mod given;
mod grids;
mod input;
mod markup;
mod open;
mod read;
mod show;
mod state;

#[cfg(test)]
mod tests;

pub(super) use state::SheetPanel;

/// Its systems, in order.
pub(super) fn add_systems(app: &mut App) {
    app.init_resource::<SheetPanel>()
        .init_resource::<crate::common::companions::TheirGear>()
        .init_resource::<crate::common::companions::CompanionSheets>()
        .add_message::<crate::common::companions::OpenCompanionSheet>()
        .add_systems(
            Update,
            (
                open::notice_closed,
                open::open_sheet,
                asks::ask_sheets,
                read::hear_sheets,
                grids::bind_grids,
                given::mark_heading,
                grids::note_gifts,
                input::switch_pages,
                show::show_pages,
                grids::draw_grids,
                grids::keep_still,
                grids::show_gift_aim,
            )
                .chain(),
        );
}
