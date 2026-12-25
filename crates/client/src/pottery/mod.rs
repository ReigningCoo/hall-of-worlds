//! The Pottery panel (glass and pottery plan PR 5, `shared::pottery`):
//! opened by the Pottery ability, a moving panel on `craft_panel` with two
//! tabs. Pottery: the five tools (Wedging Wire, the Potter's Wheel's own
//! wheel, Turning Tool, Glaze Mop, the Kiln's own firing; carried tools
//! whose sub-skills aren't known yet pale, the wheel and kiln pale away
//! from theirs) along the top, dragged or clicked down into one row of
//! steps, each step's boxes taking carried clay, Sand or Grog, Greenware, a
//! glaze and a colourant. With a form from the Forms tab, forming's tools
//! throw it into Greenware; the Kiln (with the Glaze Mop and the Kiln again
//! to glaze) fires the Greenware into the pot. What one run makes is shown
//! at its least quality with its chance, by the server's own check
//! (`Inventory::check_pottery`); Start sends the order
//! (`ClientMessage::Pottery`) and colour fills along the steps as each run
//! winds up. Forms (owner's name): the drafts tab.
//! See `docs/context/client/pottery.md`.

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

/// Opens the Pottery panel, or closes it if it is open (the Pottery ability
/// used, by `abilities`).
#[derive(Message, Clone, Copy, Debug, Default)]
pub struct OpenPottery;

pub struct PotteryPlugin;

impl Plugin for PotteryPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<bench::Bench>()
            .forget_panel::<bench::Bench>()
            .init_resource::<drag::BenchDrag>()
            .init_resource::<drag::BenchAim>()
            .init_resource::<spaces::SpaceIcons>()
            .init_resource::<tools::StepIcons>()
            .init_resource::<here::Shop>()
            .init_resource::<forms::Forms>()
            .forget_on::<OtherCharacter, forms::Forms>()
            .add_message::<OpenPottery>()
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
