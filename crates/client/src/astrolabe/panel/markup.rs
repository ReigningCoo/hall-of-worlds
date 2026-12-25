//! The panel as markup: the crystal in its ring, the address with a golden hand
//! either side, what it leads to and what can be done, then under them either
//! the planets visited or the runes one could be changed to. The pictures on
//! its buttons are `paint.rs`'s.

use crate::dom::Template;
use crate::html;

pub(super) static ASTROLABE: Template = html!(
    "astrolabe",
    r#"
<form id="astrolabe">
  <panel id="panel" title="Astrolabe" class="stone" moveable>
    <scroll id="all" max-height="86%">
      <div align="center">
        <button id="window" class="stone" title="Choose a planet" width="176" height="176"><img src="picture:astrolabe/blank"/></button>
        <span nowrap valign="middle">
          <button id="back" class="stone" title="The gate before" width="44" height="56"><img src="picture:astrolabe/blank"/></button>
          <span class="joined" nowrap valign="middle">
          <button id="rune0" class="stone" width="32" height="48"><img src="picture:astrolabe/blank"/></button>
          <button id="rune1" class="stone" width="32" height="48"><img src="picture:astrolabe/blank"/></button>
          <button id="rune2" class="stone" width="32" height="48"><img src="picture:astrolabe/blank"/></button>
          <img src="picture:astrolabe/dot" width="8" height="48"/>
          <button id="rune3" class="stone" width="32" height="48"><img src="picture:astrolabe/blank"/></button>
          <button id="rune4" class="stone" width="32" height="48"><img src="picture:astrolabe/blank"/></button>
          <button id="rune5" class="stone" width="32" height="48"><img src="picture:astrolabe/blank"/></button>
          <button id="rune6" class="stone" width="32" height="48"><img src="picture:astrolabe/blank"/></button>
          </span>
          <button id="on" class="stone" title="The next gate" width="44" height="56"><img src="picture:astrolabe/blank"/></button>
        </span>
        <p id="leads" width="328" align="center"/>
        <p id="refused" class="refused" width="328" align="center" hidden>That can't be done.</p>
        <hr/>
        <p id="hint" width="328" align="center"/>
        <scroll id="planets_scroll" max-height="176" hidden>
          <table id="planets"/>
        </scroll>
        <span id="places" class="joined" nowrap hidden>
          <button id="place0" class="stone" width="32" height="48"><img src="picture:astrolabe/blank"/></button>
          <button id="place1" class="stone" width="32" height="48"><img src="picture:astrolabe/blank"/></button>
          <button id="place2" class="stone" width="32" height="48"><img src="picture:astrolabe/blank"/></button>
          <button id="place3" class="stone" width="32" height="48"><img src="picture:astrolabe/blank"/></button>
          <button id="place4" class="stone" width="32" height="48"><img src="picture:astrolabe/blank"/></button>
          <button id="place5" class="stone" width="32" height="48"><img src="picture:astrolabe/blank"/></button>
          <button id="place6" class="stone" width="32" height="48"><img src="picture:astrolabe/blank"/></button>
          <button id="place7" class="stone" width="32" height="48"><img src="picture:astrolabe/blank"/></button>
        </span>
        <span id="picks" class="joined" width="320" hidden>
        <button id="pick0" class="stone" width="40" height="48" hidden><img src="picture:astrolabe/blank"/></button>
        <button id="pick1" class="stone" width="40" height="48" hidden><img src="picture:astrolabe/blank"/></button>
        <button id="pick2" class="stone" width="40" height="48" hidden><img src="picture:astrolabe/blank"/></button>
        <button id="pick3" class="stone" width="40" height="48" hidden><img src="picture:astrolabe/blank"/></button>
        <button id="pick4" class="stone" width="40" height="48" hidden><img src="picture:astrolabe/blank"/></button>
        <button id="pick5" class="stone" width="40" height="48" hidden><img src="picture:astrolabe/blank"/></button>
        <button id="pick6" class="stone" width="40" height="48" hidden><img src="picture:astrolabe/blank"/></button>
        <button id="pick7" class="stone" width="40" height="48" hidden><img src="picture:astrolabe/blank"/></button>
        <button id="pick8" class="stone" width="40" height="48" hidden><img src="picture:astrolabe/blank"/></button>
        <button id="pick9" class="stone" width="40" height="48" hidden><img src="picture:astrolabe/blank"/></button>
        <button id="pick10" class="stone" width="40" height="48" hidden><img src="picture:astrolabe/blank"/></button>
        <button id="pick11" class="stone" width="40" height="48" hidden><img src="picture:astrolabe/blank"/></button>
        <button id="pick12" class="stone" width="40" height="48" hidden><img src="picture:astrolabe/blank"/></button>
        <button id="pick13" class="stone" width="40" height="48" hidden><img src="picture:astrolabe/blank"/></button>
        <button id="pick14" class="stone" width="40" height="48" hidden><img src="picture:astrolabe/blank"/></button>
        <button id="pick15" class="stone" width="40" height="48" hidden><img src="picture:astrolabe/blank"/></button>
        <button id="pick16" class="stone" width="40" height="48" hidden><img src="picture:astrolabe/blank"/></button>
        <button id="pick17" class="stone" width="40" height="48" hidden><img src="picture:astrolabe/blank"/></button>
        <button id="pick18" class="stone" width="40" height="48" hidden><img src="picture:astrolabe/blank"/></button>
        <button id="pick19" class="stone" width="40" height="48" hidden><img src="picture:astrolabe/blank"/></button>
        <button id="pick20" class="stone" width="40" height="48" hidden><img src="picture:astrolabe/blank"/></button>
        <button id="pick21" class="stone" width="40" height="48" hidden><img src="picture:astrolabe/blank"/></button>
        <button id="pick22" class="stone" width="40" height="48" hidden><img src="picture:astrolabe/blank"/></button>
        <button id="pick23" class="stone" width="40" height="48" hidden><img src="picture:astrolabe/blank"/></button>
        <button id="pick24" class="stone" width="40" height="48" hidden><img src="picture:astrolabe/blank"/></button>
        <button id="pick25" class="stone" width="40" height="48" hidden><img src="picture:astrolabe/blank"/></button>
        <button id="pick26" class="stone" width="40" height="48" hidden><img src="picture:astrolabe/blank"/></button>
        <button id="pick27" class="stone" width="40" height="48" hidden><img src="picture:astrolabe/blank"/></button>
        <button id="pick28" class="stone" width="40" height="48" hidden><img src="picture:astrolabe/blank"/></button>
        <button id="pick29" class="stone" width="40" height="48" hidden><img src="picture:astrolabe/blank"/></button>
        <button id="pick30" class="stone" width="40" height="48" hidden><img src="picture:astrolabe/blank"/></button>
        <button id="pick31" class="stone" width="40" height="48" hidden><img src="picture:astrolabe/blank"/></button>
        </span>
        <button id="dial" class="stone" hidden>Dial</button>
        <p id="answer" width="328" align="center" hidden/>
        <button id="longer" class="stone" hidden>A longer address</button>
      </div>
    </scroll>
  </panel>
  <template id="row">
    <tr>
      <td><button id="planet" class="stone" width="148" height="36"><img src="picture:astrolabe/blank"/></button></td>
      <td><p id="here" width="120"/></td>
    </tr>
  </template>
</form>
"#
);
