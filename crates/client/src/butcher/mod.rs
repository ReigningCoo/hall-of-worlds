//! Bodies and butchering them (action feedback plan PR 5, `shared::butchery`;
//! combat feedback plan PR 6): every body on the level the server tells of,
//! drawn as the creature's model lying on its side with no base (never a
//! target), collapsing there when seen to die, named "Dead wolf" when
//! pointed at, vanishing when it goes; a click or tap walks into reach and
//! opens the Character panel on what it holds and the Butcher panel,
//! every part left in the colour of the quality this player would take it at
//! (red and not to be taken when beyond them), with a progress bar while one
//! is taken. See `docs/context/client/butcher.md`.

use bevy::prelude::*;

use crate::common::PointerSystems;
use crate::dom::DomInput;
use crate::player::PlayerSystems;
use crate::view3d::View3dSystems;

// Split into files (`cargo xtask lint` keeps files small).
mod bar;
mod close;
mod colours;
mod corpses;
#[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
mod debug_api;
mod fab;
mod fallen;
mod lying;
mod markup;
mod open;
mod panel;

use corpses::Corpses;
use open::Heading;
use panel::ButcherPanel;

/// Where the panel opens: right of the middle, so the player (in the
/// middle of the view) and the corpse beside them stay in view.
const AT: Vec2 = Vec2::new(1240.0, 120.0);

pub struct ButcherPlugin;

impl Plugin for ButcherPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Corpses>()
            .init_resource::<ButcherPanel>()
            .init_resource::<Heading>()
            .add_message::<open::CorpseClicked>()
            .add_systems(
                PreUpdate,
                close::close_on_escape
                    .after(PointerSystems)
                    .before(DomInput::Front),
            )
            .add_systems(
                Update,
                (
                    fab::find_corpses.in_set(crate::common::FabSystems::Find),
                    fab::offer_corpse.in_set(crate::common::FabSystems::Answer),
                ),
            )
            // After the steps there have gone, so the server has the player there.
            .add_systems(PostUpdate, open::open_on_arrival)
            .add_systems(
                PostUpdate,
                colours::colour_rows.after(crate::dom::BuildDocuments),
            )
            .add_systems(
                Update,
                (
                    (open::change_of_mind, open::follow_click, fab::take_chosen)
                        .chain()
                        .in_set(PlayerSystems::Input)
                        .after(View3dSystems::Click),
                    (
                        corpses::read_corpses,
                        fallen::keep_fallen,
                        fallen::vanish,
                        lying::lay_down,
                        panel::read_parts,
                        bar::show_bar,
                        panel::show_parts,
                        panel::answer_panel,
                        panel::look_again,
                        close::close_when_left,
                    )
                        .chain()
                        .after(PlayerSystems::Travel),
                ),
            );
        #[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
        debug_api::add(app);
    }
}

#[cfg(test)]
mod tests;
