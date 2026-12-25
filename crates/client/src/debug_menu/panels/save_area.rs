//! The Save Area panel (saved areas plan PR 4): a name, in the wilderness the
//! square's size, and Save, which saves the place the player is in as a Saved
//! Area (`SavedAreaAsk::Save`). A name already used asks "Save over?" first;
//! what the server says comes as a notice (`saved_areas.rs`).

use bevy::prelude::*;
use shared::saved_area::{DEFAULT_SQUARE, SQUARE_SIZES, SavedArea};

use crate::dom::Template;
use crate::html;

/// Its form, for the debug API.
pub(super) const FORM: &str = "debug.save_area";

/// The square sizes offered, in cells across.
pub(super) const SIZES: [u16; 5] = [16, 32, 64, 128, 256];

/// What the panel says, kept while the game runs so it opens as left.
#[derive(Resource, Clone, Debug, PartialEq, Eq)]
pub(in crate::debug_menu) struct SaveAreaForm {
    pub(super) name: String,
    /// A square of wilderness's cells across.
    pub(super) size: u16,
}

impl Default for SaveAreaForm {
    fn default() -> Self {
        Self {
            name: String::new(),
            size: DEFAULT_SQUARE,
        }
    }
}

impl SaveAreaForm {
    /// Whether the name can be saved as (letters, digits, `-` and `_`).
    pub(super) fn is_good(&self) -> bool {
        SavedArea::is_good_name(self.name.trim()) && SQUARE_SIZES.contains(&self.size)
    }
}

/// The panel and the requester asking before saving over a Saved Area.
pub(super) static SAVE_AREA: Template = html!(
    "debug_menu.save_area",
    r#"
<form id="debug.save_area">
  <panel id="panel" moveable>
    <span nowrap valign="middle">
      <label for="name">Name</label>
      <input id="name" type="text" width="240"/>
    </span>
    <span id="size_row" nowrap valign="middle" hidden>
      <label for="size">Size</label>
      <select id="size" width="130">
        <option value="16">16 × 16</option>
        <option value="32">32 × 32</option>
        <option value="64">64 × 64</option>
        <option value="128">128 × 128</option>
        <option value="256">256 × 256</option>
      </select>
    </span>
    <span nowrap align="right">
      <button id="save" class="main" disabled>Save</button>
    </span>
  </panel>
  <dialog id="asking" title="Save Area" depth="1" hidden>
    <p id="question" class="medium" width="320"/>
    <footer>
      <button id="overwrite" class="danger">Save Over</button>
      <button id="keep">Cancel</button>
    </footer>
  </dialog>
</form>
"#
);

#[cfg(test)]
mod tests;
