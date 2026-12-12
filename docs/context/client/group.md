# client: group

Groups (the owner's name for parties; groups plan PR 2 of 6, `docs/context/groups.md`): the player's group as the server tells it, kept in `common::OwnGroup`; the invite requester (Allow / Deny); the Group panel (G, the Group button, or chat's `/group`). Not the rules (`shared::group`, the server's `connections/group`), nor the `/group` commands and the Group chat tab (`client: chat`), nor members shown down the left (PR 3).

## Files

- `crates/client/src/group/mod.rs`: `GroupPlugin`: `OwnGroup`, `GroupPanel`, `Asked`, the `OpenGroupPanel` message; the button and requester spawned at startup, the rest chained in `Update`.
- `group/state.rs`: `GroupPanel` (the open document, its table's rows by index as `Row::Member` or `Row::Invited`, who can be invited and the one chosen, `dirty`), `Asked` (an invite waiting: who by, their name).
- `group/read.rs`: `apply` (`GroupNews` into `OwnGroup` and `Asked`: `Members` replaces members, invites and the limit, forgetting vitals and effects of anyone gone; `Invited` and `Uninvited` (only by the same asker); `Effects`; `Ended`), `read_server` (also members' `Vitals { who: Some }` as `ToldVitals`; `Welcome` forgets all only for another character, as moving between planets sends it again), `forget_when_gone` (logging out or losing the connection: the server tells the group again on logging in).
- `group/asked.rs`: the requester ("Ann invites you to their group."), shown while `Asked` holds one; Allow or Deny (a press outside denies) sends `GroupAsk::Answer`.
- `group/open.rs`: `toggle_panel` (G, `Action::Group`, or the button opens or closes it; `OpenGroupPanel` opens or raises it), `notice_closed` (its close button, leaving the game).
- `group/show.rs`: `invitable` (other players in sight, `Other::player` with their `HoverName`, not in the group nor invited, alphabetical), `list_invitable` (while open), `show_panel` (the dropdown, Invite greyed when full, with nobody, or for a member not leading; "You are not in a group."; a row per member: crown for the leader, faint offline, Promote (greyed offline) and Remove for the leader on others; a row per invite with Cancel for the leader; "n / size"; Leave while in a group), `NOBODY`.
- `group/input.rs`: `ask_of` (the dropdown's choice, Invite by the chosen name, Promote, Remove, Cancel by the row, Leave), `read_events`.
- `group/button.rs`: the Group button (`hud/group`, left 168, after Chat; `delapouite/meeple-group`, tip "Group"), hidden while connecting.
- `group/markup.rs`: `PANEL` (`group/panel`, a `panel moveable`: `who`, `invite`, `alone`, the `members` table from the `member` and `invited` templates, `count`, `leave`), `ASKED` (`group_asked/dialog`), `BUTTON`.

## Public API

- `GroupPlugin`. What it keeps is `common::OwnGroup` (with `common::OpenGroupPanel` to open the panel); its key is `common::Action::Group`.

## Depends on

- `common`: `OwnGroup`, `OpenGroupPanel`, `ToldVitals`, `Action`, `Preferences`, `GameView`, `Session`, `Other`, `HoverName`.
- `connection`: `FromServer`, `ToServer`.
- `dom`: the markup, `Dom`, `UiEvent`, `UiValue`; `widgets`: `ButtonPressed`, `ButtonTooltip`, `UiId`.
- `shared::group`, `shared::protocol`.

## Used by

- `chat` writes `OpenGroupPanel` and reads `OwnGroup` for `/group`'s names and completion.

## Notes

- Group news is also read by `chat`, which says refusals and the group ending as system lines.
- Not `common::Group`: that name is Settings' groups of keys.
