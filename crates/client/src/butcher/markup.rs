//! The Butcher panel as markup: a row for each part left, its name on a dark
//! strip so every quality's colour shows (`colours.rs`), its weight and Take.

use crate::dom::Template;
use crate::html;

pub(super) static BUTCHER: Template = html!(
    "butcher",
    r#"
<form id="butcher">
  <panel id="panel" moveable>
    <p id="waiting" class="faint" width="400">Looking...</p>
    <p id="empty" class="faint" width="400" hidden>Nothing is left to take.</p>
    <scroll id="scroll" max-height="360" hidden>
      <table id="parts" class="striped" cellpadding="4"/>
    </scroll>
  </panel>
  <template id="part">
    <tr>
      <td fills><span class="tip"><p id="name" width="240"/></span></td>
      <td><p id="weight" width="70"/></td>
      <td><button id="take">Take</button></td>
    </tr>
  </template>
</form>
"#
);
