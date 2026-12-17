//! The talk panel as markup: one of several alike, by building
//! (`talk#<key>/...`). Its title names who is behind the door. The quests
//! page is a list of what the giver has, or one quest in full with its
//! buttons; it is written out by `quests_page`. A shop's has a Trade button
//! at the bottom, opening the trade window (`trade`) in its place. The Way
//! Inn's sellers of rooms (Garrick, the barkeeps) list the larger rooms not
//! had yet, a button each (`room.<tier>`). A town Inn's or Tavern's has a
//! Hirelings tab (`hirelings_page`): who is on its board today, one in full
//! with the share of coins offered, their wage and Hire.

use crate::dom::Template;
use crate::html;

pub(super) static TALK: Template = html!(
    "talk",
    r#"
<form id="talk">
  <panel id="panel" moveable>
    <tab-bar id="tabs" hidden>
      <option>Quests</option>
      <option>Hirelings</option>
    </tab-bar>
    <div id="quests_page" width="460">
      <div id="list" class="tight"/>
      <div id="detail" hidden>
        <h2 id="title"/>
        <div id="paras"/>
        <p id="steps_head"/>
        <div id="steps" class="tight"/>
        <p id="reward"/>
        <span>
          <button id="accept" class="main">Accept</button>
          <button id="turn_in" class="main">Complete</button>
          <button id="enter" class="main" hidden/>
          <button id="decline">Decline</button>
          <button id="back">Back</button>
        </span>
      </div>
      <p id="rooms_head" hidden/>
      <div id="rooms" class="tight"/>
      <p id="refused" class="warning" hidden/>
    </div>
    <div id="hirelings_page" width="460" hidden>
      <p id="h_none" hidden>No one is looking for work here today.</p>
      <div id="hirelings" class="tight"/>
      <div id="hireling_detail" hidden>
        <h2 id="h_title"/>
        <p id="h_line" class="faint"/>
        <p id="h_attributes"/>
        <p id="h_gear"/>
        <label for="h_share">Share of coins found:</label>
        <toggle-row id="h_share">
          <option>0%</option>
          <option>10%</option>
          <option>25%</option>
          <option>50%</option>
        </toggle-row>
        <p id="h_wage"/>
        <span>
          <button id="hire" class="main">Hire</button>
          <button id="h_back">Back</button>
        </span>
      </div>
      <p id="h_said" hidden/>
      <p id="h_refused" class="warning" hidden/>
    </div>
    <span id="trade_row" hidden>
      <button id="trade" class="main">Trade</button>
    </span>
    <template id="offer"><button id="offer" class="quiet"/></template>
    <template id="hint"><p id="hint" class="faint"/></template>
    <template id="para"><p id="para"/></template>
    <template id="step"><p id="step"/></template>
    <template id="room"><button id="room" class="quiet"/></template>
    <template id="hireling"><button id="hireling" class="quiet"/></template>
  </panel>
</form>
"#
);
