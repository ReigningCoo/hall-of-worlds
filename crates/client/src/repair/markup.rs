//! The Repair panel as markup: a moving panel with four tabs (Everything,
//! Wearing, Carrying, Nearby) over one list, a row for each item that can
//! be repaired or cleaned (its picture in a slot, any shape shrunk to one place (`colours.rs` fills it), its name as a button
//! choosing it, its condition and ceiling), each row on a background
//! coloured by how well the item works (`colours.rs`). Under it, the item
//! chosen: the tools it needs as `craft_panel`'s octagons (red-edged when
//! none is to hand), what it uses, the time, how much comes back, and
//! Repair or Clean. Above it the Worker (`craft_panel::Workers`): a hireling
//! chosen mends the item chosen for the player, or its own things.

use crate::dom::Template;
use crate::{craft_worker, html};

pub(super) static REPAIR: Template = html!(
    "repair",
    concat!(
        r#"
<form id="repair">
  <panel id="panel" title="Repair" moveable left="60" top="22">
    <tab-bar id="tabs">
      <option>Everything</option>
      <option>Wearing</option>
      <option>Carrying</option>
      <option>Nearby</option>
    </tab-bar>
    <p id="empty" class="faint" width="520" hidden>Nothing here needs repairing.</p>
    <scroll id="scroll" max-height="320">
      <table id="items" cellpadding="4"/>
    </scroll>
    <hr/>
    <span nowrap valign="middle">"#,
        craft_worker!(),
        r#"<button id="own" hidden title="It mends the worst of its own things it can">Its own things</button>
    </span>
    <p id="pick" class="faint" width="520">Choose an item to see what mending it needs.</p>
    <div id="details" hidden>
      <p id="chosen" class="medium" width="520"/>
      <span id="tools_row" nowrap valign="middle">
        <p id="needs_words" class="faint">Needs</p>
        <canvas id="tools"/>
      </span>
      <p id="uses" width="520"/>
      <p id="time" width="520"/>
      <p id="back" width="520"/>
      <p id="refused" class="refused" width="520" hidden/>
      <button id="go" class="main">Repair</button>
    </div>
  </panel>
  <template id="row">
    <tr id="row">
      <td><object-slot id="picture"/></td>
      <td fills><button id="choose" class="quiet" width="280"/></td>
      <td><p id="condition" width="190"/></td>
    </tr>
  </template>
</form>
"#
    )
);

/// Under the list on the Nearby tab when nothing is near.
pub(super) const NOTHING_NEAR: &str = "Nothing near needs repairing: face a crafting bench \
    to clean its tools, or stand by what lies on the ground.";
