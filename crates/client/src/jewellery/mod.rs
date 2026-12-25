//! The Jewellery panel (jewellery plan PR 4, `shared::jewellery`): opened
//! by the Jewellery ability, a moving panel on `craft_panel` with two tabs.
//! Make: the eight tools (Crucible, Draw Plate, Jeweller's Hammer, Pliers,
//! Blowpipe, Graver, Burnisher, the Lapidary Wheel's Lap; those whose
//! sub-skills aren't known yet pale) along the top, dragged or clicked down
//! into two rows of steps as Cooking's, a Blowpipe or Pliers step clicked
//! to join both rows; each step's boxes taking carried ingots, blanks,
//! leather cords, gems, rings and necklaces, an abrasive and a potion. With
//! a design from the Designs tab the rows make a ring or necklace (or its
//! blanks); without one a rough gem is cut at the Lap, or a piece's stones
//! reset by a lone Burnisher. What one run makes is shown at its least
//! quality with its chance and the beyond-skill note, by the server's own
//! check (`Inventory::check_jewellery`); Start sends the order
//! (`ClientMessage::Jewellery`) and colour fills along the steps as each run
//! winds up. Designs (owner's name): the drafts tab.
//! See `docs/context/client/jewellery.md`.

mod bench;
mod checker;
#[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
mod debug_api;
mod designs;
mod drag;
mod fit;
mod here;
mod lanes;
mod limits;
mod markup;
mod open;
mod order;
mod places;
mod refusals;
mod rows;
mod run;
mod side;
mod spaces;
mod tools;
mod words;

use bevy::prelude::*;

use crate::common::PointerSystems;
use crate::connection::{ForgetOn, OtherCharacter};
use crate::dom::{DomInput, HoldObjects};

/// Opens the Jewellery panel, or closes it if it is open (the Jewellery
/// ability used, by `abilities`).
#[derive(Message, Clone, Copy, Debug, Default)]
pub struct OpenJewellery;

pub struct JewelleryPlugin;

impl Plugin for JewelleryPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<bench::Bench>()
            .forget_panel::<bench::Bench>()
            .init_resource::<drag::BenchDrag>()
            .init_resource::<drag::BenchAim>()
            .init_resource::<spaces::SpaceIcons>()
            .init_resource::<here::Shop>()
            .init_resource::<designs::Designs>()
            .forget_on::<OtherCharacter, designs::Designs>()
            .add_message::<OpenJewellery>()
            .add_systems(
                PreUpdate,
                (
                    drag::press_bench
                        .after(PointerSystems)
                        .after(DomInput::Find)
                        .before(DomInput::Presses)
                        .before(HoldObjects),
                    drag::drop_on_bench.after(HoldObjects),
                ),
            )
            .add_systems(
                Update,
                (
                    open::open_panel,
                    open::bind_panel,
                    open::notice_closed,
                    open::tell_open,
                    here::keep_shop,
                    designs::spawn_book,
                    side::answer_panel,
                    designs::answer_designs,
                    run::follow_run,
                    rows::draw_rows,
                    fit::fit_side,
                    side::show_side,
                    designs::show_designs,
                    run::show_fill,
                )
                    .chain(),
            );
        #[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
        debug_api::add(app);
    }
}

#[cfg(test)]
mod tests;
