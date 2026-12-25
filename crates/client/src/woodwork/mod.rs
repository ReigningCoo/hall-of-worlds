//! The Woodwork panel (woodwork plan PR 4, `shared::woodwork`): opened by
//! the Woodwork ability, a moving panel on `craft_panel` with two tabs.
//! Woodwork: every tool along the top (those not known yet pale, the Lathe
//! too away from a Workbench), dragged or clicked down into one row of
//! steps (owner: linear, as Alchemy's), each step's boxes taking logs and
//! wood (carried or lying in reach) and oil or a potion to finish; with no
//! plan one Saw, Froe or Drawknife processes a log or piece, with a plan
//! from the Plans tab the row makes it. What one run makes is shown at its
//! least quality with its chance, by the server's own check
//! (`Inventory::check_woodwork`); Start sends the order
//! (`ClientMessage::Woodwork`) and colour fills along the steps as each run
//! winds up. Plans (owner's name): writing plans (drafts) and using them.
//! See `docs/context/client/woodwork.md`.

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
mod plans;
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

/// Opens the Woodwork panel, or closes it if it is open (the Woodwork
/// ability used, by `abilities`).
#[derive(Message, Clone, Copy, Debug, Default)]
pub struct OpenWoodwork;

pub struct WoodworkPlugin;

impl Plugin for WoodworkPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<bench::Bench>()
            .forget_panel::<bench::Bench>()
            .init_resource::<drag::BenchDrag>()
            .init_resource::<drag::BenchAim>()
            .init_resource::<spaces::SpaceIcons>()
            .init_resource::<tools::ToolIcons>()
            .init_resource::<here::Shop>()
            .init_resource::<plans::Plans>()
            .forget_on::<OtherCharacter, plans::Plans>()
            .add_message::<OpenWoodwork>()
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
                    plans::spawn_book,
                    side::answer_panel,
                    plans::answer_plans,
                    run::follow_run,
                    rows::draw_rows,
                    fit::fit_side,
                    side::show_side,
                    plans::show_plans,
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
