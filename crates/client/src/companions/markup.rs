//! The Companions panel as markup: a row per companion owned (name, what it
//! is and where, its stance as a dropdown), with room on the right for a
//! hireling's script and toggles (companions plan PR 12).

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
    </tr>
  </template>
</form>
"#
);
