//! The player's orders to their own companions (companions plan PR 4): the
//! news of them kept in `common::companions::OwnCompanions`, Stance ▸ and
//! Companions in the menu of choices on one, and the Companions panel (a
//! moving panel listing every companion owned with its stance; the Group
//! panel shows the same as a section). Orders go to the server as
//! `CompanionAsk`, which it checks; a pet newly owned is asked a name, and
//! any can be renamed from the panel (`naming.rs`). A pet's tricks are
//! chosen and trained in its row and under Tricks ▸ (`tricks.rs`,
//! `fab_tricks.rs`; companions plan PR 9). A hireling's script and toggles
//! are chosen in its row (`script.rs`; PR 12).
//! A hireling knocked out is opened like a body to take back what it was
//! given (`loot.rs`; PR 13). A companion's own Character panel is
//! `sheet/` (companions' home plan PR 8). See `docs/context/client/companions.md`.

use bevy::prelude::*;

mod fab;
mod fab_tricks;
mod input;
mod loot;
mod markup;
mod naming;
mod open;
mod read;
mod script;
mod sheet;
mod show;
mod state;
mod tricks;
mod work;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tricks_tests;

use crate::common::companions::{OpenCompanionsPanel, OwnCompanions};

pub struct CompanionsPlugin;

impl Plugin for CompanionsPlugin {
    fn build(&self, app: &mut App) {
        sheet::add_systems(app);
        app.init_resource::<OwnCompanions>()
            .init_resource::<state::CompanionsPanel>()
            .init_resource::<naming::Naming>()
            .add_observer(naming::stop_naming)
            .init_resource::<loot::Heading>()
            .add_systems(Startup, naming::spawn_naming)
            .add_message::<OpenCompanionsPanel>()
            .add_systems(
                Update,
                (
                    fab::offer_orders.in_set(crate::common::FabSystems::Answer),
                    fab::take_chosen,
                    fab_tricks::offer_tricks.in_set(crate::common::FabSystems::Answer),
                    fab_tricks::take_trick,
                    loot::offer_open.in_set(crate::common::FabSystems::Answer),
                    loot::take_open,
                    (loot::change_of_mind, loot::open_on_arrival).chain(),
                ),
            )
            .add_systems(
                Update,
                (
                    read::read_server,
                    read::forget_when_gone,
                    open::notice_closed,
                    open::open_panel,
                    input::read_events,
                    show::show_panel,
                    naming::show_naming,
                    naming::answer_naming,
                )
                    .chain(),
            );
    }
}
