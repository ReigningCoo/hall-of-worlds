//! The Companions panel as markup: a row per companion owned (name, what it
//! is and where, its stance as a dropdown, a hireling's morale and pay
//! (PR 11), room for a hireling's script and
//! toggles (companions plan PR 12), a pet's trick and training (PR 9), Leave here or Call at The Way Inn, and
//! Rename and Dismiss), and the question Dismiss asks first; the naming
//! requester (`naming.rs`).

use crate::dom::Template;
use crate::html;

pub(super) static PANEL: Template = html!(
    "companions",
    r#"
<form id="companions">
  <panel id="panel" title="Companions" moveable left="25%" top="25%">
    <p id="none" class="faint" width="420">You have no companions.</p>
    <table id="list" class="striped" cellpadding="4"/>
  </panel>
  <template id="row">
    <tr>
      <td fills><p id="name" width="150"/></td>
      <td><p id="what" class="faint" width="130"/></td>
      <td><select id="stance" width="140"><option>Follow</option></select></td>
      <td><p id="script" class="faint" width="140"/></td>
      <td><p id="pay" class="faint" width="200"/></td>
      <td><select id="trick" width="150"><option value="none">No trick</option></select></td>
      <td><select id="train" width="170"><option value="train">Train...</option></select></td>
      <td>
        <button id="leave" disabled>Leave here</button>
        <button id="call" disabled hidden>Call</button>
      </td>
      <td><button id="rename">Rename</button></td>
      <td><button id="dismiss">Dismiss</button></td>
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
