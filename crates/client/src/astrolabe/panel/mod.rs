//! The Astrolabe's panel (endgame decision 16): the player's own, drawn as the
//! Astrolabe is, to choose the gate they step out of the inn opposite. Pressing
//! the crystal shows the planets they have visited, the golden hands turn to
//! the planet's other gates, and a rune they know can be changed for another.
//! It only asks (`ClientMessage::Astrolabe`): the server decides, and what it
//! says (`common::Astrolabe`) is what is shown.

mod close;
mod crystal;
mod fab;
mod longer;
mod marble;
mod markup;
mod open;
mod paint;
mod pictures;
mod press;
mod reveal;
mod show;
mod state;
mod words;

use bevy::prelude::*;

use crate::common::{FabSystems, PointerSystems, UseAstrolabe};
use crate::dom::{BuildDocuments, DomInput};
use crate::player::PlayerSystems;
pub(super) use state::Panel;

pub(super) struct PanelPlugin;

impl Plugin for PanelPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            UiMaterialPlugin::<crystal::PanelCrystal>::default(),
            UiMaterialPlugin::<marble::Marble>::default(),
        ))
        .add_message::<UseAstrolabe>()
        .init_resource::<Panel>()
        .init_resource::<open::Heading>()
        .init_resource::<pictures::PanelPictures>()
        .add_systems(Startup, pictures::name_blanks)
        .add_systems(
            PreUpdate,
            close::close_on_escape
                .after(PointerSystems)
                .before(DomInput::Front),
        )
        // After the steps there have gone, so the server has the player at it.
        .add_systems(PostUpdate, open::open_on_arrival.before(BuildDocuments))
        .add_systems(
            Update,
            (
                (fab::take_chosen, open::change_of_mind, open::use_astrolabe)
                    .chain()
                    .in_set(PlayerSystems::Input),
                fab::offer_astrolabe.in_set(FabSystems::Answer),
                (
                    close::close_when_left,
                    press::answer_panel,
                    show::show_panel,
                )
                    .chain()
                    .after(PlayerSystems::Travel)
                    .after(super::News),
                crystal::follow.after(super::look::follow),
                reveal::reveal.after(show::show_panel),
            ),
        )
        .add_systems(
            PostUpdate,
            (marble::lay, crystal::set, paint::paint).after(BuildDocuments),
        );
    }
}

#[cfg(test)]
mod tests;
