//! The Set Trap requester's markup.

use crate::dom::Template;
use crate::html;

pub(super) static SET_TRAP: Template = html!(
    "set_trap",
    r#"
<form id="set_trap">
  <dialog id="asking" title="Set Trap" depth="1" hidden>
    <p id="words" class="medium" width="400"/>
    <select id="what" width="400">
      <option>Nothing</option>
    </select>
    <p id="after_words" class="medium" width="400">Set off after</p>
    <select id="after" width="400">
      <option>Nothing: it goes off by itself</option>
    </select>
    <footer>
      <button id="place">Choose Place</button>
      <button id="cancel">Cancel</button>
    </footer>
  </dialog>
</form>
"#
);
