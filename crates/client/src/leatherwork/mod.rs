//! The Leatherwork panel (leatherwork plan PR 6, `shared::leatherwork`,
//! `shared::tanning`): opened by the Leatherwork ability, a moving panel on
//! `craft_panel` with two tabs. Work: the four tools (Round Knife, Awl,
//! Last, Stamps; those whose sub-skills aren't known yet pale) and the
//! Tannery's Vat (pale away from one) along the top, dragged or clicked
//! down into one row of steps, each step's boxes taking carried hides and
//! what tans them, leather, thread or a sinew, buckles, rivets and bottles.
//! The Vat alone tans a hide, its hides listed with the time left and Take
//! out; tools make a template from the Templates tab. What one run makes
//! is shown at its least quality with its chance, by the server's own
//! check (`Inventory::check_leatherwork`); Start sends the order
//! (`ClientMessage::Leatherwork`) and colour fills along the steps as each
//! run winds up. Templates (owner's name): the drafts tab.
//! See `docs/context/client/leatherwork.md`.

mod bench;
mod checker;
#[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
mod debug_api;
mod drag;
mod fit;
mod here;
mod limits;
mod markup;
mod open;
mod order;
mod refusals;
mod rows;
mod run;
mod side;
mod spaces;
mod templates;
mod tools;
mod vat;
mod words;

use bevy::prelude::*;

use crate::common::PointerSystems;
use crate::connection::{ForgetOn, OtherCharacter};
use crate::dom::{DomInput, HoldObjects};

/// Opens the Leatherwork panel, or closes it if it is open (the
/// Leatherwork ability used, by `abilities`).
#[derive(Message, Clone, Copy, Debug, Default)]
pub struct OpenLeatherwork;

pub struct LeatherworkPlugin;

impl Plugin for LeatherworkPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<bench::Bench>()
            .forget_panel::<bench::Bench>()
            .init_resource::<drag::BenchDrag>()
            .init_resource::<drag::BenchAim>()
            .init_resource::<spaces::SpaceIcons>()
            .init_resource::<tools::StepIcons>()
            .init_resource::<here::Shop>()
            .init_resource::<vat::Vat>()
            .init_resource::<templates::Templates>()
            .forget_on::<OtherCharacter, templates::Templates>()
            .add_message::<OpenLeatherwork>()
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
                    vat::ask_vat,
                    vat::read_vat,
                    templates::spawn_book,
                    side::answer_panel,
                    vat::answer_vat,
                    templates::answer_templates,
                    run::follow_run,
                    rows::draw_rows,
                    fit::fit_side,
                    side::show_side,
                    vat::show_vat,
                    templates::show_templates,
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
