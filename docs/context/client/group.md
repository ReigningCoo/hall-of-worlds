# client: group

Groups (the owner's name for parties; groups plan PRs 2 and 3 of 6, `docs/context/design/social.md`): the player's group as the server tells it, kept in `common::OwnGroup`, with the companions down the left (companions plan PR 3, `CompanionNews::Shown`); the invite requester (Allow / Deny); the Group panel (G, the Group button, or chat's `/group`); the other members down the left (picture, Health and Mana bars, effects). Not the rules (`shared::group`, the server's `connections/group`), nor the `/group` commands and the Group chat tab (`client: chat`).

## Files

- `crates/client/src/group/mod.rs`: `GroupPlugin`: `OwnGroup`, `GroupPanel`, `Asked`, the `OpenGroupPanel` message; the button and requester spawned at startup, the rest chained in `Update`.
- `group/state.rs`: `GroupPanel` (the open document, its table's rows by index as `Row::Member` or `Row::Invited`, who can be invited and the one chosen, `dirty`), `Asked` (an invite waiting: who by, their name).
- `group/read.rs`: `apply` (`GroupNews` into `OwnGroup` and `Asked`: `Members` replaces members, invites and the limit, forgetting vitals, effects and places of anyone gone; `Invited` and `Uninvited` (only by the same asker); `Effects`; `Where` (a mate's place on the player's map, or gone from it, for `minimap`'s dots); `Ended`), `read_server` (also members' and companions' `Vitals { who: Some }` as `ToldVitals`, and `CompanionNews::Shown` into `OwnGroup::companions`; `Welcome` forgets all only for another character, as moving between planets sends it again), `forget_when_gone` (logging out or losing the connection, companions too: the server tells them again on logging in). After losing the connection (`doubt_when_gone`, `state::MayHaveEnded`) the next welcome forgets the group, as one that ended meanwhile is never told of; a welcome to another world keeps it, as nothing is told again then.
- `group/asked.rs`: the requester ("Ann invites you to their group."), shown while `Asked` holds one; Allow or Deny (a press outside denies) sends `GroupAsk::Answer`.
- `group/open.rs`: `toggle_panel` (G, `Action::Group`, or the button opens or closes it; `OpenGroupPanel` opens or raises it), `notice_closed` (its close button, leaving the game).
- `group/show.rs`: `invitable` (other players in sight, `Other::player` with their `HoverName`, not in the group nor invited, alphabetical), `list_invitable` (while open), `show_panel` (the dropdown, Invite greyed when full, with nobody, or for a member not leading; "You are not in a group."; a row per member: crown for the leader, faint offline, Promote (greyed offline) and Remove for the leader on others; a row per invite with Cancel for the leader; "n / size", `OwnGroup::count`: members, their hirelings and invites; Leave while in a group), `NOBODY`.
- `group/input.rs`: `ask_of` (the dropdown's choice, Invite by the chosen name, Promote, Remove, Cancel by the row, Leave), `read_events`.
- `group/button.rs`: the Group button (`hud/group`, left 168, after Chat; `delapouite/meeple-group`, tip "Group"), hidden while connecting.
- `group/members.rs` (PR 3): `MEMBERS` (`group_members/list`, 64 down (under the status lines) and 8 in from the top left of `dom::top_strip()`, by margins, with no `<form>` round it, which would take the pointer across the window, inside the safe area as every document placed by its edges (`phone`), holding the `entries` canvas), `spawn_members`, `bind_members` (`MembersCanvas`).
- `group/entries.rs`: `Entry` (id, name, look, faint, which bars, effects showing, `small`, `given`: `TakesGiven` on the player's own companions, so things are given by letting go on them, companions' home plan PR 7), `shown` (the player's own companions first, then each other member in the server's order followed by their companions (companions plan PR 3, `OwnGroup::companions`); effects by `effect_bar::timed`, none before the tick is known or while offline; companions small in a group, full size alone, faint while knocked out, a pet's Health bar only, a hireling's Mana once told it has some), `draw_entries` (drawn again whenever that changes, in a column aligned right so companions sit right-aligned under their owner).
- `group/entry.rs`: `spawn_entry` (an entry on a dark box, `Pressable` with `MemberEntry(id)`: the picture (`ItemPicture` of `item_art::character_look_at` from the `EntityLook`, the square `Look::Character` tokens show, `PORTRAIT` 48 px or 32 for a companion, cached by look), the name, a Health bar over a Mana bar (`widgets::spawn_progress_bar` in the vitals circle's red and blue, `MemberBar`), and effects as 18 px icons (14 a companion's; `effect_bar::spawn_effect_icon`, shaded and with the effect bar's popup); offline or knocked out: picture and name faint), `MemberEntry`, `MemberBar`.
- `group/bars.rs`: `share`, `fill_bars` (each bar from `OwnGroup::vitals` by `ToldVitals::now`, refilled locally, empty until told), `target_member` (a click or tap on an entry sets `common::Target` to them, member or companion, seen or not).
- `group/fab.rs` (FAB menu plan PR 2): `offer_group` (Group ▸ on `FabCategory::Player`: Invite, Promote, Remove always in place, greyed by `invite_refused` and `member_refused`), `take_chosen` (`GroupAsk::Invite` by name, `Promote`, `Remove`).
- `group/companions.rs` (companions plan PR 4): the panel's section of the player's own companions from `common::companions::OwnCompanions`: `show_companions` (a row each, name and stance dropdown, drawn again when they change or the panel opens; "You have no companions."), `ask_of` (a row's new stance as `CompanionAsk::Stance`, the Companions button as `OpenCompanionsPanel`).
- `group/markup.rs`: `PANEL` (`group/panel`, a `panel moveable`: `who`, `invite`, `alone`, the `members` table from the `member` and `invited` templates, `count`, `leave`; then `companions` (the button), `no_companions`, the `companion_list` table from the `companion` template), `ASKED` (`group_asked/dialog`), `BUTTON`.

## Public API

- `GroupPlugin`. What it keeps is `common::OwnGroup` (with `common::OpenGroupPanel` to open the panel); its key is `common::Action::Group`.

## Depends on

- `common`: `OwnGroup`, `OpenGroupPanel`, `companions` (`OwnCompanions`, `OpenCompanionsPanel`, the stances' dropdown lines), `ToldVitals`, `Action`, `Preferences`, `GameView`, `Session`, `Other`, `HoverName`, `ServerTick`, `Target`.
- `effect_bar`: `spawn_effect_icon`, `timed`; `item_art`: `ItemPicture`, `character_look_at`.
- `connection`: `FromServer`, `ToServer`.
- `dom`: the markup, `Dom`, `UiEvent`, `UiValue`, `top_strip`; `widgets`: `ButtonPressed`, `ButtonTooltip`, `UiId`, `Pressable`, `Progress`, `spawn_progress_bar`.
- `shared::group`, `shared::protocol`.

## Used by

- `chat` writes `OpenGroupPanel` and reads `OwnGroup` for `/group`'s names and completion.
- `minimap` reads `OwnGroup::places` for mates' dots.

## Notes

- Group news is also read by `chat`, which says refusals and the group ending as system lines.
- Not `common::Group`: that name is Settings' groups of keys.
