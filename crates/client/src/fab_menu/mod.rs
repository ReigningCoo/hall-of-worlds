//! The menu of choices (a radial "FAB" menu): a right click, a right press
//! held still, or a finger held still on the play area opens a ring of round
//! buttons round the point, each an action for what is there, grouped ones
//! in a submenu ring, ones out of reach greyed. What it is about is
//! `common::FabMenu`; feature modules offer their items for it and act on
//! `common::FabChosen`. See `docs/context/client/fab_menu.md`.

mod also_here;
mod close;
mod draw;
mod examine;
mod geometry;
mod item;
mod layout;
mod open;
mod pick;
mod shown;
mod state;
mod things;

use bevy::prelude::*;

use crate::common::{FabMenu, FabSystems, GameView};
use crate::dom::DomInput;

/// The menu of choices.
pub struct FabMenuPlugin;

impl Plugin for FabMenuPlugin {
    fn build(&self, app: &mut App) {
        let playing = not(in_state(GameView::Connecting));
        app.init_resource::<state::Using>()
            .init_resource::<open::Pending>()
            .configure_sets(
                Update,
                (
                    FabSystems::Clear,
                    FabSystems::Find,
                    FabSystems::Settle,
                    FabSystems::Answer,
                    FabSystems::Show,
                )
                    .chain(),
            )
            .add_systems(
                PreUpdate,
                (pick::use_menu, open::open_menu, open::eat_tap)
                    .chain()
                    .in_set(FabSystems::Use)
                    .after(DomInput::Send)
                    .before(DomInput::Front)
                    .run_if(playing),
            )
            .add_systems(
                Update,
                (
                    (close::close_when_gone, clear_items)
                        .chain()
                        .in_set(FabSystems::Clear),
                    things::settle.in_set(FabSystems::Settle),
                    (also_here::offer_also_here, examine::offer_examine).in_set(FabSystems::Answer),
                    (close::close_when_empty, draw::draw_menu)
                        .chain()
                        .in_set(FabSystems::Show),
                    examine::examine,
                ),
            );
    }
}

/// Last frame's items go: owners offer them again this frame.
fn clear_items(mut menu: ResMut<FabMenu>) {
    if !menu.items.is_empty() {
        menu.items.clear();
    }
}
