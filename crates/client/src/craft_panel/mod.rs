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
// Drafts (crafting foundations PR 3) are used by each item craft's panel,
// the first of them Woodwork's: none is built yet.
#[allow(dead_code)]
mod draft_book;
#[allow(dead_code)]
mod draft_writer;
mod ghost;
mod inputs;
mod markup;
mod name_box;
mod octagon;
mod option_value;
mod picture;
mod press;
mod run;
mod side;
mod tabs;
mod tool;
#[allow(dead_code)]
mod work_space;

use bevy::prelude::*;

pub use about::tool_tip;
pub use book::{BookPress, BookRow, book_press, show_asking, show_book};
#[allow(unused_imports)]
pub use draft_book::{beyond_words, draft_about, draft_entries, draft_item, draft_row};
#[allow(unused_imports)]
pub use draft_writer::{
    DraftPress, DraftWriter, automatic_name, draft_press, show_draft_writer, write_ask,
};
pub use ghost::{Ghost, Wants, ghost_shown, ghosts};
pub use inputs::{Input, Inputs, Refusal, swap};
pub use name_box::show_name_box;
pub use octagon::Octagon;
pub use option_value::{FIELDS, OptionValue, any, asked, asking, ui_name, values, words};
pub use picture::{EMPTY_TINT, space_shown, spawn_picture, spawn_place};
pub use press::{Press, Presser, pick_up_input, pick_up_tool};
pub use run::{Fill, Running, Wash, paint_fill, run_done, spawn_running};
pub use side::{fit_side, press_count, show_buttons};
pub use tabs::{BOOK, DESIGN, chosen_tab, show_tab};
pub use tool::{
    DRAG_PIXELS, TOOL, ToolLook, ToolShape, WRONG, spawn_insert_mark, spawn_step, spawn_tool,
};
#[allow(unused_imports)]
pub use work_space::{draft_shown, output_item, work_refusal};

pub struct CraftPanelPlugin;

impl Plugin for CraftPanelPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(UiMaterialPlugin::<octagon::OctagonMaterial>::default())
            .add_systems(PostUpdate, octagon::give_octagons);
    }
}

#[cfg(test)]
mod tests;
