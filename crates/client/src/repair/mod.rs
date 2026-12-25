//! The Repair panel (durability plan PR 6, `shared::durability`'s
//! `repair/`): opened by the Repair ability, a moving panel with four tabs
//! (Everything, Wearing, Carrying, Nearby: the bench faced's tools and
//! what lies in reach) listing every item that can be repaired or cleaned,
//! each on a background coloured red to green by how well it works
//! (effectiveness, not the raw condition), with its condition and ceiling.
//! Choosing one (a click or a tap) shows the tools it needs (red-edged when
//! not to hand), what it uses, the time and how much comes back; Repair or
//! Clean asks the server (`UseAbility { Repair, target }`). See
//! `docs/context/client/repair.md`.

mod answer;
mod colours;
#[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
mod debug_api;
mod details;
mod fab;
mod here;
mod markup;
mod open;
mod panel;
mod rows;
mod show;
mod worker;

use bevy::prelude::*;

use crate::connection::ForgetOn;

/// Opens the Repair panel, or closes it if it is open (the Repair ability
/// used, by `abilities`). With an item (Repair in the menu of choices on
/// it), opens it on Everything with that item chosen, or chooses it in the
/// panel open.
#[derive(Message, Clone, Copy, Debug, Default)]
pub struct OpenRepair {
    pub item: Option<shared::id::Id>,
}

pub struct RepairPlugin;

impl Plugin for RepairPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<panel::RepairPanel>()
            .forget_panel::<panel::RepairPanel>()
            .init_resource::<show::HammerIcon>()
            .add_message::<OpenRepair>()
            .add_systems(
                Update,
                (
                    open::open_panel,
                    open::bind_panel,
                    open::notice_closed,
                    open::tell_open,
                    answer::answer_panel,
                    answer::follow_repair,
                    rows::show_rows,
                    show::show_details,
                    worker::show_workers,
                )
                    .chain(),
            )
            .add_systems(
                Update,
                (
                    fab::offer_repair.in_set(crate::common::FabSystems::Answer),
                    fab::repair_chosen,
                ),
            )
            .add_systems(
                PostUpdate,
                (colours::fill_slots, colours::colour_rows).after(crate::dom::BuildDocuments),
            );
        #[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
        debug_api::add(app);
    }
}

#[cfg(test)]
mod tests;
