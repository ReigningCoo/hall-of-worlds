//! The Smithing panel (smithing plan PR 4, `shared::smithing`): opened by
//! the Smith ability, a moving panel on `craft_panel` with two tabs.
//! Smithing: the eleven steps' tools along the top (those whose sub-skills
//! aren't known yet pale), dragged or clicked down into one row of steps
//! (owner: linear, as Alchemy's and Woodwork's), each step's boxes taking
//! carried ingots, blanks, kindling and a bottle to quench in. With a
//! pattern from the Patterns tab an ingot is shaped into its blank or the
//! blank finished; with none, Weld and fold welds two ingots and Found
//! alloys them. What one run makes is shown at its least quality with its
//! chance and the beyond-skill note, by the server's own check
//! (`Inventory::check_smithing`) at the Forge faced, a town's, or with what
//! is carried; Start sends the order (`ClientMessage::Smith`) and colour
//! fills along the steps as each run winds up. Patterns (owner's name): the
//! drafts tab, writing patterns and using them.
//! See `docs/context/client/smithing.md`.

mod bench;
#[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
mod debug_api;
mod drag;
mod fit;
mod here;
mod limits;
mod markup;
mod open;
mod order;
mod patterns;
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

/// Opens the Smithing panel, or closes it if it is open (the Smith ability
/// used, by `abilities`).
#[derive(Message, Clone, Copy, Debug, Default)]
pub struct OpenSmithing;

pub struct SmithingPlugin;

impl Plugin for SmithingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<bench::Bench>()
            .forget_panel::<bench::Bench>()
            .init_resource::<drag::BenchDrag>()
            .init_resource::<drag::BenchAim>()
            .init_resource::<spaces::SpaceIcons>()
            .init_resource::<tools::StepIcons>()
            .init_resource::<here::Forge>()
            .init_resource::<patterns::Patterns>()
            .forget_on::<OtherCharacter, patterns::Patterns>()
            .add_message::<OpenSmithing>()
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
                    here::keep_forge,
                    patterns::spawn_book,
                    side::answer_panel,
                    patterns::answer_patterns,
                    run::follow_run,
                    rows::draw_rows,
                    fit::fit_side,
                    side::show_side,
                    patterns::show_patterns,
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
