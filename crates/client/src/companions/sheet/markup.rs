//! A companion's Character panel as markup (companions' home plan PR 8):
//! its name (something held let go of on it is given to it, as on its entry
//! down the left), tabs, and a page for each: Character (what it is, its
//! morale, Health and Mana, attributes), Inventory (what it wears and its
//! pack, as grids like a bench's), Skills (those it knows, indented under
//! their parents) and Spells (a hireling's spellbook). What can be long
//! scrolls within half the window's height, so its end can be reached.

use crate::dom::Template;
use crate::html;

/// The grids' columns are `COLUMNS` (a test checks).
pub(super) static SHEET: Template = html!(
    "companions.sheet",
    r#"
<form id="companion_sheet">
  <panel id="panel" title="Companion" moveable left="30%" top="20%">
    <p id="who" class="medium" width="440"/>
    <tab-bar id="tabs">
      <option>Character</option>
      <option>Inventory</option>
      <option>Skills</option>
      <option>Spells</option>
    </tab-bar>
    <div id="character_page" width="440">
      <p id="what"/>
      <p id="morale" class="faint"/>
      <p id="vitals"/>
      <scroll id="attributes_scroll" max-height="50%">
        <table id="attributes" class="striped" cellpadding="4"/>
      </scroll>
    </div>
    <div id="inventory_page" width="440" hidden>
      <p id="read_only" class="faint" hidden>Their things are changed only in your room at The Way Inn, with them there.</p>
      <p id="no_pack" class="faint" hidden>Pets carry only in a collar, panniers or saddle they wear.</p>
      <scroll id="grids_scroll" max-height="50%">
        <div id="grids">
          <small>Wearing</small>
          <object-grid id="worn" type="item" places="packed" stacks="false" columns="8"/>
          <small>Pack</small>
          <object-grid id="pack" type="item" places="packed" stacks="false" columns="8"/>
        </div>
      </scroll>
    </div>
    <div id="skills_page" width="440" hidden>
      <p id="no_skills" class="faint" hidden>They know no skills yet.</p>
      <scroll id="skills_scroll" max-height="50%">
        <table id="skills" class="striped" cellpadding="4"/>
      </scroll>
    </div>
    <div id="spells_page" width="440" hidden>
      <p id="no_spells" class="faint" hidden>Their spellbook is empty.</p>
      <scroll id="spells_scroll" max-height="50%">
        <table id="spells" class="striped" cellpadding="4"/>
      </scroll>
    </div>
  </panel>
  <template id="attribute">
    <tr>
      <td fills><p id="attribute_name" width="320"/></td>
      <td><p id="attribute_value" width="90"/></td>
    </tr>
  </template>
  <template id="skill">
    <tr>
      <td fills><p id="skill_name" width="320"/></td>
      <td><p id="skill_value" width="90"/></td>
    </tr>
  </template>
  <template id="spell">
    <tr>
      <td fills><p id="spell_name" width="410"/></td>
    </tr>
  </template>
</form>
"#
);

/// Each grid's columns.
pub(super) const COLUMNS: u8 = 8;

/// The pages, in the tab bar's order.
pub(super) const PAGES: [&str; 4] = [
    "companion_sheet/character_page",
    "companion_sheet/inventory_page",
    "companion_sheet/skills_page",
    "companion_sheet/spells_page",
];
