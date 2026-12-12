//! Groups (the owner's name for parties; groups plan PR 2 of 6): the player's
//! group as the server tells it (`common::OwnGroup`), the invite requester,
//! and the Group panel (G, the Group button, or chat's `/group`). The rules
//! are `shared::group`'s; the `/group` commands are chat's. See
//! `docs/context/client/group.md`.

use bevy::prelude::*;

mod asked;
mod button;
mod input;
mod markup;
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
            .add_message::<OpenGroupPanel>()
            .add_systems(Startup, (button::spawn_button, asked::spawn_asked))
            .add_systems(Update, (button::bind_button, button::show_button))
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
                )
                    .chain(),
            );
    }
}
