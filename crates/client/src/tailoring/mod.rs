//! The Tailoring panel (tailoring plan PR 6, `shared::tailoring`): opened by
//! the Tailor ability, a moving panel on `craft_panel` with two tabs.
//! Tailoring: the six tools (Cards, Spindle, Band Loom, Vat, Shears,
//! Needle; those whose sub-skills aren't known yet pale) along the top,
//! dragged or clicked down into one row of steps, each step's boxes taking
//! carried fibre, thread, cloth, bottles of Dye, a bottle of water or a
//! potion. With no design the row works fibre, thread or cloth (a process:
//! carding or combing, spinning, plying, weaving with the loom's options,
//! dyeing, fulling, felt); with a design from the Designs tab it cuts out
//! and sews it. What one run makes is shown at its least quality with its
//! chance and the beyond-skill note, by the server's own check
//! (`Inventory::check_tailoring`); Start sends the order
//! (`ClientMessage::Tailor`) and colour fills along the steps as each run
//! winds up. Designs (owner's name): the drafts tab.
//! See `docs/context/client/tailoring.md`.

mod bench;
mod checker;
#[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
mod debug_api;
mod designs;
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
mod tools;
mod words;

use bevy::prelude::*;

use crate::common::PointerSystems;
use crate::connection::{ForgetOn, OtherCharacter};
use crate::dom::{DomInput, HoldObjects};

/// Opens the Tailoring panel, or closes it if it is open (the Tailor
/// ability used, by `abilities`).
#[derive(Message, Clone, Copy, Debug, Default)]
pub struct OpenTailoring;

pub struct TailoringPlugin;

impl Plugin for TailoringPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<bench::Bench>()
            .forget_panel::<bench::Bench>()
            .init_resource::<drag::BenchDrag>()
            .init_resource::<drag::BenchAim>()
            .init_resource::<spaces::SpaceIcons>()
            .init_resource::<here::Shop>()
            .init_resource::<designs::Designs>()
            .forget_on::<OtherCharacter, designs::Designs>()
            .add_message::<OpenTailoring>()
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
