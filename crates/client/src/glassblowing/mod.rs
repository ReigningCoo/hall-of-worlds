//! The Glassblowing panel (glass and pottery plan PR 5,
//! `shared::glassblowing`): opened by the Glassblowing ability, a moving
//! panel on `craft_panel` with two tabs. Glassblowing: the five tools (Glass
//! Pot, Blowing Iron, Jacks, Pontil; those whose sub-skills aren't known yet
//! pale) and the Glass Furnace's own Lehr (pale away from one) along the
//! top, dragged or clicked down into one row of steps, each step's boxes
//! taking carried Sand, Lime, a flux, a colourant and glass. The Glass Pot
//! alone melts a batch into glass; the other tools blow a form from the
//! Forms tab out of a piece of glass, perhaps into a mould. What one run
//! makes is shown at its least quality with its chance, by the server's own
//! check (`Inventory::check_glassblowing`); Start sends the order
//! (`ClientMessage::Glassblow`) and colour fills along the steps as each run
//! winds up. Forms (owner's name): the drafts tab.
//! See `docs/context/client/glassblowing.md`.

mod bench;
mod checker;
#[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
mod debug_api;
mod drag;
mod fit;
mod forms;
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
mod tools;
mod words;

use bevy::prelude::*;

use crate::common::PointerSystems;
use crate::connection::{ForgetOn, OtherCharacter};
use crate::dom::{DomInput, HoldObjects};

/// Opens the Glassblowing panel, or closes it if it is open (the
/// Glassblowing ability used, by `abilities`).
#[derive(Message, Clone, Copy, Debug, Default)]
pub struct OpenGlassblowing;

pub struct GlassblowingPlugin;

impl Plugin for GlassblowingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<bench::Bench>()
            .forget_panel::<bench::Bench>()
            .init_resource::<drag::BenchDrag>()
            .init_resource::<drag::BenchAim>()
            .init_resource::<spaces::SpaceIcons>()
            .init_resource::<tools::StepIcons>()
            .init_resource::<here::Works>()
            .init_resource::<forms::Forms>()
            .forget_on::<OtherCharacter, forms::Forms>()
            .add_message::<OpenGlassblowing>()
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
                    here::keep_works,
                    forms::spawn_book,
                    side::answer_panel,
                    forms::answer_forms,
                    run::follow_run,
                    rows::draw_rows,
                    fit::fit_side,
                    side::show_side,
                    forms::show_forms,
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
