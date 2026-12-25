//! What the crafting panels share (owner, 2026-11-28: the Magic, Cooking and
//! Alchemy panels made consistent, and future crafts built on the same): a
//! moving panel with a design tab and a book tab; the book tab's rows
//! (picture with its popup, name, favourite star, a load button, Remove
//! asked first, favourites at the top); the Name box; the tools along the
//! top, octagons of one size, locked ones pale; the gold insert mark; the
//! column of buttons on the right with the picture of what is made under
//! them. Markup pieces are macros for a panel's own `html!`
//! (`markup.rs`); the rest are helpers and spawners each panel calls with
//! its form. See `docs/context/client/craft_panel.md`.

mod about;
mod book;
mod chance;
mod draft_book;
mod draft_extras;
mod draft_writer;
mod extra_options;
mod field_options;
#[cfg(test)]
pub mod field_tests;
mod follow;
#[cfg(test)]
mod follow_tests;
mod footwear_value;
mod front;
mod garment_options;
mod ghost;
mod inputs;
mod jewel_value;
mod letting_go;
mod made_plan;
mod markup;
mod name_box;
mod octagon;
mod only_made;
mod option_asking;
mod option_value;
mod picture;
mod press;
mod run;
mod runs;
mod side;
mod tabs;
mod tool;
mod work_space;
mod worker;

use bevy::prelude::*;

pub use about::tool_tip;
pub use book::{BookPress, BookRow, book_press, show_asking, show_book};
pub use chance::{chance_words, percent};
pub use draft_book::{beyond_words, draft_entries, draft_item, draft_row};
pub use draft_writer::{DraftPress, DraftWriter, draft_press, show_draft_writer, write_ask};
#[cfg(test)]
pub use extra_options::{ExtraKey, extra_asking};
pub use follow::RunNews;
pub use ghost::{Ghost, Wants, ghost_shown, ghosts};
pub use inputs::{Input, Inputs, Refusal, swap};
pub use name_box::show_name_box;
pub use octagon::Octagon;
pub use only_made::{constructions_only, footwear_only, materials_only, trap_only};
pub use option_asking::asking;
pub use option_value::{FIELDS, OptionValue, any, asked, ui_name, values, words};
pub use picture::{EMPTY_TINT, space_shown, spawn_picture, spawn_place};
pub use press::{Press, Presser, pick_up_input, pick_up_tool};
pub use run::{Fill, Running, Wash, paint_fill, run_done, spawn_running, stop_run};
pub use runs::{no_waste, runs_in_a_row, take_count, take_grams, take_kind};
pub use side::{fit_side, press_count, show_buttons};
pub use tabs::{BOOK, DESIGN, chosen_tab, show_tab};
pub use tool::{
    DRAG_PIXELS, TOOL, ToolLook, ToolShape, WRONG, spawn_insert_mark, spawn_step, spawn_tool,
};
// A work piece's box: for the crafts that keep work pieces between runs
// (Smithing's blanks); Woodwork's parts are wood stock.
pub use work_space::draft_shown;
#[allow(unused_imports)]
pub use work_space::work_refusal;
pub use worker::{Workers, work_ask};

use crate::connection::{ForgetOn, OtherCharacter};

pub struct CraftPanelPlugin;

impl Plugin for CraftPanelPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Workers>()
            .forget_on::<OtherCharacter, Workers>()
            .add_plugins(UiMaterialPlugin::<octagon::OctagonMaterial>::default())
            .add_systems(PostUpdate, octagon::give_octagons)
            .add_systems(Update, front::come_in_front);
    }
}

#[cfg(test)]
mod garment_tests;
#[cfg(test)]
mod tests;
