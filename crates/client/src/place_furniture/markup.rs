//! The Place panel as markup: what is being put down, what the player is
//! told (why not here, or how), and Turn, Next and Done.

use crate::dom::Template;
use crate::html;

pub(super) static PLACE: Template = html!(
    "place",
    r#"
<form id="place">
  <panel id="panel" title="Place" moveable>
    <p id="item" width="300"/>
    <p id="words" class="faint" width="300"/>
    <div>
      <button id="turn">Turn</button>
      <button id="next">Next</button>
      <button id="done">Done</button>
    </div>
  </panel>
</form>
"#
);
