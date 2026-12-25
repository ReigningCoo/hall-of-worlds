//! The Companions panel as markup: a few short lines per companion owned,
//! narrow enough for a phone, in a scroll (name, what it
//! is and where, its stance as a dropdown, a hireling's morale and pay
//! (PR 11), a hireling's script as a dropdown and its toggles as checkboxes
//! (companions plan PR 12), a pet's trick and training (PR 9), Leave here or Call at The Way Inn, and
//! Character (its own panel, companions' home plan PR 8), Rename and
//! Dismiss), and the question Dismiss asks first; the naming
//! requester (`naming.rs`).

use crate::dom::Template;
use crate::html;

pub(super) static PANEL: Template = html!(
    "companions",
    r#"
<form id="companions">
  <panel id="panel" title="Companions" moveable left="25%" top="25%">
    <p id="none" class="faint" width="420">You have no companions.</p>
    <scroll id="scroll" max-height="60%">
      <table id="list" class="striped" cellpadding="4"/>
    </scroll>
  </panel>
  <template id="row">
    <tr>
      <td fills>
        <div width="400">
          <span><p id="name" class="medium"/><p id="what" class="faint"/></span>
          <p id="pay" class="faint"/>
          <span>
            <select id="stance" width="140"><option>Follow</option></select>
            <select id="script" width="230"><option value="own">Its own</option></select>
            <select id="trick" width="230"><option value="none">No trick</option></select>
          </span>
          <span id="toggles">
            <input id="potions" type="checkbox" label="Potions"/>
            <input id="spells" type="checkbox" label="Spells"/>
            <input id="coins" type="checkbox" label="Coins"/>
            <input id="hold" type="checkbox" label="Hold"/>
          </span>
          <span>
            <select id="train" width="140"><option value="train">Train...</option></select>
            <button id="sheet">Character</button>
            <button id="rename">Rename</button>
            <button id="leave" disabled>Leave here</button>
            <button id="call" disabled hidden>Call</button>
            <button id="dismiss">Dismiss</button>
          </span>
        </div>
      </td>
    </tr>
  </template>
  <dialog id="asking" title="Dismiss" depth="1" hidden>
    <p id="question" class="medium" width="360"/>
    <footer>
      <button id="really_dismiss" class="danger">Dismiss</button>
      <button id="keep">Cancel</button>
    </footer>
  </dialog>
</form>
"#
);

/// What to call a pet newly owned, or any companion renamed.
pub(super) static NAMING: Template = html!(
    "naming",
    r#"
<form id="naming">
  <dialog id="dialog" title="Name" depth="1" hidden>
    <p id="question" class="medium" width="360">.</p>
    <input id="name" type="text" width="240"/>
    <footer>
      <button id="cancel">Cancel</button>
      <button id="ok" class="main">OK</button>
    </footer>
  </dialog>
</form>
"#
);
