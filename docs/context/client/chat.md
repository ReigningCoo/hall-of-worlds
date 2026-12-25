# client: chat

The chat panel (multiplayer chat plan PRs 2 and 3 of 3; the rules and the server's side were PR 1, `shared::chat` and the server's `connections/chat`): a black panel at the bottom left, above the Character, Quest Log, Trade and Chat buttons and clear of the action bar until moved by its grip or resized by a corner (both remembered), with a Global tab, a Group tab once opened, and one tab per conversation told, the lines the server sends, and a box to type in that takes items dropped on it. Not the rules of commands, lengths or who hears what, which are `shared::chat`'s and the server's.

## Files

- `crates/client/src/chat/mod.rs`: `ChatPlugin`: the `Chat` resource, `spawn_chat` at startup, `read_keys` in `PreUpdate` (`DomInput::Send`, after the widgets' presses and before the system menu's Esc), the rest chained in `Update`.
- `chat/state.rs`: `Chat` (tabs, the tab chosen, Tab's `completion` while it shows, the player's name from `Welcome`, the last teller for `/r`, lines sent for Up and Down (50), `by_key`, `tabs_changed`), `Tab` (`TabKey` Global, `Group` (`group_tab` makes it after Global, `on_group`) or `Tell(name)`, its last `LINES_KEPT` 500 lines, `added` ever, `unread`), `Line` (kind `Said` / `Me` / `System` / `Group`, name, staff mark, `Where`, words, when it came by this computer's clock). Tells match tabs by `shared::name::key`; Global can't be closed. Closing a tab reads the one shown in its place.
- `chat/send.rs`: `typed`: a line typed into what it does (`Typed`: `Ask(ChatAsk)`, `Trade(Id)` or `Nothing`) by `shared::chat::parse`: plain words said, or told on a Tell tab, or to the group on the Group tab; `/tell` opens or chooses the tab (alone, only that); `/group` by `group.rs` (`Typed::Group(GroupAsk)`, `Typed::GroupPanel`); `/r` the last teller or "No one has told you anything yet."; `/help`, unknown commands and lines too long answered here as system lines worded from `chat.ftl`; `/me` and `/claim` to the server; `/trade` by `trade.rs`. A claim code is never kept in the lines sent. `worded`, `HELP`.
- `chat/group.rs`: `group_typed`: `/group` alone opens the Group panel; `invite` by the name typed; `cancel`, `remove` (`kick`) and `promote` found by name in `common::OwnGroup` (else a system line: no name, not in a group, not a member, no invite); `leave` (not in a group, said here); `chat` and `/g` choose the Group tab, any words going on as `ChatAsk::Group`. Who may do what is the server's to judge.
- `chat/trade.rs`: `trade_with`: `/trade name` matched against `common::TradePartners` (exactly, case ignored, else the only one beginning with it), or the system line why not (usage, busy in a trade, nobody, won't trade).
- `chat/complete.rs`: Tab completion's rules, plain Rust: `complete(text, Names)` finds what the end of the line completes (`Kind`: a command word after `/`, trailing spaces left off; the first name after `/tell` (and its short forms) or `/trade`, `"` optional, `/trade`'s taking spaces; `/group`'s subcommand and then its name (`complete/group.rs`: `invite` a player, `remove` and `promote` a member, `cancel` someone invited, the whole rest as the name; `Kind::GroupSub`, `GroupName`); a player after an `@` at the start or after a character that isn't a letter or digit), `Completion` (head kept, stem typed, matches, the one shown): `shown`, `suggestion` (the grey rest, quotes round a name with spaces), `taken`, `cycle`, `type_through` (case ignored, written as the match has it, matches narrowed), `sends` (Enter sends: `/help`, `/group`, `/group leave`, `/trade name`, `/group remove name` and the like).
- `chat/candidates.rs`: `player_names` (tabs, the last teller, players in sight; once each by `shared::name::key`, never the player's own, alphabetical), `partner_names` (the trade window's list, none greyed), `member_names` (the group's others), `invited_names`.
- `chat/suggest.rs`: `suggest` (Tab and Shift+Tab with the caret at the end show or cycle the suggestion in the box's `suffix`, the text unchanged; Right arrow, Space and Enter take it; a character typed over it moves across; anything else drops it) and `drop_suggestion`. The box has already typed this frame, so a Space or character is seen in its text.
- `chat/receive.rs`: `read_server` (`Welcome`: the player's name, another character's chat starting afresh; `ServerMessage::Chat`), `take` (tells to and from into the teller's tab, setting the last teller; system lines into the tab chosen; group lines into the Group tab, made if need be; the rest Global), `group_news` (the group's refusals, and its ending, "You are no longer in a group.", as system lines in the tab chosen), `kept` (system lines worded with their args; the player's own tell shown with their name).
- `chat/words.rs`: `runs` (a line as `widgets::Run`s: `[12:45pm] ` or `[12:45] ` grey when shown, a gold crown from the icon font for a staff mark, the bold name green on the same planet, blue in the Hall or Inn, orange elsewhere, white for the player, then `: words` (a group line's words in `GROUP_WORDS`, pale blue); `* name words` for `/me`; a bold gold `*** SYSTEM *** ` before system lines), `name_at` (which run is the name), `time_words`, `name_colour`.
- `chat/markup.rs`: `PANEL` (`chat/panel`, a `panel grip resizable class="chat"` 400 × 240 at left 8, bottom 50, in its own document on `top_strip`: the `tab-bar` `tabs` (on more rows when there are many, never pushing out the buttons beside it), `close_tab` (hidden on Global) and `close`, the `scroll` `log` holding the `canvas` `lines`, the text box `say`, 256 places, `accepts-items`), `BUTTON` (`hud/chat`, left 128), `spawn_chat` (the place and size saved, set on the panel before it is first placed), `remember_place` (`widgets::PanelMoved` and `PanelResized` into `ChatPrefs::at` and `size` once let go), `bind_parts` (the panel `ChatPanel`, the box `takes_keys = false`, the log `widgets::StickToBottom`, the canvas a column), `show_button` (hidden while connecting).
- `chat/icon.rs`: `chat_icon`, a speech bubble drawn in code in the Character button's ink.
- `chat/keys.rs`: `read_keys`: while the box has the keyboard, `suggest` first (Tab never reaches Next Target), then Return sends (`/trade` writing `common::OpenTradeWith`, `/group` alone `common::OpenGroupPanel`, its asks `ClientMessage::Group`) (and gives the keyboard back if Enter or `/` gave it), Esc or a press elsewhere gives it back, Up and Down step through lines sent; then every key is taken, so nothing else sees them.
- `chat/open.rs`: `open_by_key` (`common::Action::Chat`, Enter, and `ChatCommand`, `/`, which starts the line with `/`: open the panel and give the box the keyboard), `focus_on_drop` (an item dropped on the box, `common::DroppedOnText`, gives it the keyboard), `read_presses` (tabs chosen, the close buttons, the Chat button opening or closing it).
- `chat/panel.rs`: `show_panel` (hidden when closed, `common::ChatPrefs::closed`, or while connecting), `show_tabs` (`Dom::set_options`, a dot before unread ones), `tab_words`.
- `chat/lines.rs`: `show_lines`: the chosen tab's lines as `widgets::styled_text`s in the canvas, only new ones added, all again when the tab, the time settings or the player's name change.
- `chat/fab.rs` (FAB menu plan PR 2): `offer_tell` (Tell on `FabCategory::Player`), `take_chosen` (their tab opened and chosen, the panel opened, the keyboard in the box).
- `chat/names.rs`: `LineName`, `click_name`: a click or tap on someone else's name (found from `TextLayoutInfo`'s runs and their `StyledRun`) opens their tab with the keyboard in the box.

## Public API

- `ChatPlugin`. Its settings are `common::ChatPrefs` (in `Preferences`), shown by `system_menu`'s Gameplay page; its keys are `common::Action::Chat` and `ChatCommand`.

## Depends on

- `common`: `Preferences` (`ChatPrefs`, controls), `Wording`, `GameView`, `DroppedOnText`, `unix_now`, `local_hour_minute`, `TradePartners`, `OpenTradeWith`, `OwnGroup`, `OpenGroupPanel`, `Other`, `HoverName`.
- `connection`: `FromServer`, `ToServer`.
- `dom`: the markup, `Dom`, `UiEvent`, `Hit`, `Click`, `Solid`, `DomInput`.
- `widgets`: `TextBox`, `TextCursor` (`at_end`), `TextFocus`, `SoftKeyPressed`, `styled_text` / `Run` / `StyledRun`, `StickToBottom`, `ButtonTooltip`, `UiId`, `PanelMoved`, `PanelResized`.
- `shared::chat` (`parse`, `COMMANDS`, `target_of`, `complete_alone`, `GROUP_SUBCOMMANDS`, `group_target`, `group_alone`), `shared::group` (`GroupAsk`, `GroupNews`, `GroupRefusal`), `shared::name`, `shared::lang`.

## Used by

- Nothing yet.

## Notes

- The time is the local system time each line arrived (`ChatPrefs::show_time`, `clock_24`).
- Lines are kept for the session only, 500 a tab.
- Items in a line are shown by `widgets`' styled text as their pictures, with their popups; the ids in a line are the server's snapshots taken when it was sent, asked after through `item_text` (`LookUpItems`) as any item not carried. An item not carried when sent is refused by the server with a system line ("You can only show items you carry.").
- Bold is Lexend's own bold weight: the font is variable, so no other file is needed.
