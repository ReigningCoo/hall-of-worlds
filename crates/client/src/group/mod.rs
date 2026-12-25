//! Groups (the owner's name for parties; groups plan PR 2 of 6): the player's
//! group as the server tells it (`common::OwnGroup`), the invite requester,
//! the Group panel (G, the Group button, or chat's `/group`), and the other
//! members down the left (PR 3: picture, bars, effects), with a section of the
//! player's own companions and their stances (companions plan PR 4). The rules
//! are `shared::group`'s; the `/group` commands are chat's. See
//! `docs/context/client/group.md`.

use bevy::prelude::*;

mod asked;
mod bars;
mod button;
mod companions;
mod entries;
mod entry;
mod fab;
mod input;
mod markup;
mod members;
mod open;
mod read;
mod show;
mod state;

#[cfg(test)]
mod tests;

use crate::common::{OpenGroupPanel, OwnGroup};

pub struct GroupPlugin;

impl Plugin for GroupPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<OwnGroup>()
            .init_resource::<state::GroupPanel>()
            .init_resource::<state::Asked>()
            .init_resource::<state::MayHaveEnded>()
            .add_observer(read::doubt_when_gone)
            .add_message::<OpenGroupPanel>()
            .add_systems(
                Startup,
                (
                    button::spawn_button,
                    asked::spawn_asked,
                    members::spawn_members,
                ),
            )
            .add_systems(Update, (button::bind_button, button::show_button))
            .add_systems(
                Update,
                (
                    fab::offer_group.in_set(crate::common::FabSystems::Answer),
                    fab::take_chosen,
                ),
            )
            .add_systems(
                Update,
                (
                    members::bind_members,
                    entries::draw_entries,
                    bars::fill_bars,
                    bars::target_member,
                )
                    .chain()
                    .after(read::read_server),
            )
            .add_systems(
                Update,
                (
                    read::read_server,
                    read::forget_when_gone,
                    open::notice_closed,
                    open::toggle_panel,
                    asked::answer_asked,
                    asked::show_asked,
                    input::read_events,
                    show::list_invitable,
                    show::show_panel,
                    companions::show_companions,
                )
                    .chain(),
            );
    }
}
