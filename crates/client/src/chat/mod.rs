//! Chat (multiplayer chat plan PR 2 of 3): a panel at the bottom left with a
//! Global tab and one per conversation told, the lines the server sends, and a
//! box reading its own keys; Enter and `/` open it, the Chat button opens or
//! closes it. The rules (commands, lengths, lines) are `shared::chat`.

mod candidates;
mod complete;
mod fab;
mod group;
mod icon;
mod keys;
mod lines;
mod markup;
mod names;
mod open;
mod panel;
mod receive;
mod send;
mod state;
mod suggest;
mod trade;
mod words;

#[cfg(test)]
mod group_tests;
#[cfg(test)]
mod tests;

use bevy::prelude::*;

use crate::common::GameView;
use crate::dom::DomInput;

pub struct ChatPlugin;

impl Plugin for ChatPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<state::Chat>()
            .add_systems(Startup, markup::spawn_chat)
            .add_systems(
                PreUpdate,
                keys::read_keys
                    .after(DomInput::Presses)
                    .before(DomInput::Front)
                    .in_set(DomInput::Send)
                    .run_if(not(in_state(GameView::Connecting))),
            )
            .add_systems(
                Update,
                (
                    markup::bind_parts,
                    markup::remember_place,
                    markup::show_button,
                    receive::read_server,
                    open::read_presses,
                    open::focus_on_drop,
                    fab::take_chosen,
                    open::open_by_key.run_if(not(in_state(GameView::Connecting))),
                    panel::show_panel,
                    panel::show_tabs,
                    lines::show_lines,
                )
                    .chain(),
            )
            .add_systems(
                Update,
                fab::offer_tell.in_set(crate::common::FabSystems::Answer),
            );
    }
}
