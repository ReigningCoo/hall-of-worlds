//! The Group panel, the invite requester and the Group button as markup.
//! The panel: an Invite row (players seen, as the trade window's top), then
//! the members (the leader's crown, offline ones faint) with Promote and
//! Remove for the leader, then invites waiting with Cancel, then the count
//! against the server's limit and Leave; then the player's own companions
//! with their stances (companions plan PR 4) and Companions, opening that
//! panel.

use crate::dom::Template;
use crate::html;

pub(super) static PANEL: Template = html!(
    "group",
    r#"
<form id="group">
  <panel id="panel" title="Group" moveable left="20%" top="20%">
    <span nowrap valign="middle">
      <select id="who" width="260" disabled>
        <option>Nobody to invite</option>
      </select>
      <button id="invite" disabled>Invite</button>
    </span>
    <p id="alone" class="faint" width="380">You are not in a group.</p>
    <table id="members" class="striped" cellpadding="4"/>
    <span nowrap valign="middle">
      <p id="count" fills>.</p>
      <button id="leave" hidden>Leave</button>
    </span>
    <span nowrap valign="middle">
      <p class="medium" fills>Your companions</p>
      <button id="companions">Companions</button>
    </span>
    <p id="no_companions" class="faint" width="380">You have no companions.</p>
    <table id="companion_list" class="striped" cellpadding="4"/>
  </panel>
  <template id="member">
    <tr>
      <td><img id="crown" class="gold" src="icon:lorc/laurel-crown" width="16" height="16"/></td>
      <td fills><p id="name" width="170"/></td>
      <td><button id="promote">Promote</button></td>
      <td><button id="remove">Remove</button></td>
    </tr>
  </template>
  <template id="companion">
    <tr>
      <td fills><p id="companion_name" width="200"/></td>
      <td><select id="companion_stance" width="140"><option>Follow</option></select></td>
    </tr>
  </template>
  <template id="invited">
    <tr>
      <td><p width="16"> </p></td>
      <td fills><p id="invited_name" width="170"/></td>
      <td><p class="faint">Invited...</p></td>
      <td><button id="cancel">Cancel</button></td>
    </tr>
  </template>
</form>
"#
);

/// Invited to a group: Allow or Deny, a requester over the game; a press
/// outside denies.
pub(super) static ASKED: Template = html!(
    "group_asked",
    r#"
<form id="group_asked">
  <dialog id="dialog" title="Group" depth="1" hidden>
    <p id="who" class="medium" width="360">.</p>
    <footer>
      <button id="deny">Deny</button>
      <button id="allow" class="main">Allow</button>
    </footer>
  </dialog>
</form>
"#
);

/// 8 from the window's bottom, right of the Chat button (128 from the left,
/// 34 across, 6 between).
pub(super) static BUTTON: Template = html!(
    "group.button",
    r#"
<button id="group" form="hud" left="168" bottom="8" width="34" height="34">
  <img src="icon:delapouite/meeple-group"/>
</button>
"#
);
