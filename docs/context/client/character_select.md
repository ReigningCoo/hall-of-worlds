# client: character_select

The Character Select screen: the account's characters in a grid on the left, each standing to the same scale with their name and when they were last played, the latest first, and a "+" to make another while the server allows; the chosen one described on the right (as the Character tab would, from their save) with when they were made, and Play, a red Delete (after a requester) and Cancel; Change User at the bottom left while logged in to an account (`common::AccountEmail`), sending `common::LoginChoice::ChangeUser`, with Link Discord beside it while the server says the account can link it (`common::AccountDiscord`), sending `LoginChoice::LinkDiscord`, then "Discord linked". It only shows `common::CharacterSelect` and sends `common::CharacterChoice`; `connection` talks to the server. Making a character is `character_create`'s. Native and web.

## Files

- `crates/client/src/character_select/mod.rs`: `CharacterSelectPlugin` (registered with `login`'s in `lib.rs`, as the plugin tuples are full); its systems run only while `CharacterSelect::open`.
- `screen.rs`: the screen as markup (`dom`: `CHARACTER_SELECT`): a full-screen `modal` dialog, depth 10 (`widgets::MENU_DEPTH`), hidden, with two columns as tall as it (`valign="stretch"`): "Characters" over a `scroll` that `fills`, holding the grid's `canvas` (which `bind_screen` gives the wrapping `Grid` the cells go in), with Change User's row under it; and the right column 380 wide: name, words, a gap that `fills`, Created, and Play / Delete / Cancel at the right. The Delete requester is a second dialog (`asking`, depth 11). `bind_screen` gives the buttons their `Button` and `Answer`; `show_screen` shows the layer while `CharacterSelect::open`.
- `cells.rs`: `fill_cells` (again whenever the list changes: a button per character, `CharacterSelect::sorted`, with its `item_art::portrait_look` picture 128 × 192, name and `common::local_date_time` of last played; then the "+" cell if `can_create`), `show_chosen` (the chosen cell `Selected`, its words light), `Cell`.
- `chosen.rs`: `Chosen` (resource: the character chosen, and whether Delete is being asked about), `keep_chosen` (on a new list: the same one if still there, or else the latest).
- `info.rs`: `show_info` (name, `character::describe_listed` (its first line the gender beside the kind), "Created ...", set with `Dom::set_text`; Play and Delete disabled with nothing chosen, and Play while `LinkFirst` (`usable`); "No characters yet" when there are none).
- `change_user.rs`: `show_change_user`: its row, under the grid, is `hidden` unless `AccountEmail` is kept (never for a guest or single player).
- `discord.rs`: `show_discord` (Link Discord shown for `CanLink`, `MustLink` ("This server is for its Discord's members: link Discord to play.") or `Failed`; while it must be linked (`LinkFirst`, kept through a failed link) Play is greyed (`info.rs`) and `presses` ignores Play and "+"; "Log in with Discord in your browser to link it." while `Linking` waits on the server, with Link Discord still there to press again if the page was closed; "Discord linked"; why it failed in red above the row, or that it can only be done at the server's own address in a browser), `Linking` (resource: pressed, not answered yet), `LinkFirst` (resource). Tests.
- `presses.rs`: `press_buttons` (a cell chooses its character, "+" sends `CharacterChoice::New`, Play `Play(id)`, Delete opens the requester, Cancel `Cancel`, Change User `LoginChoice::ChangeUser`; while the requester is up, only its answers count).
- `requester.rs`: `Answer`, and `show_requester`: "Delete <name>? This can't be undone.", the `asking` dialog with a red Delete (`CharacterChoice::Delete(id)`) and Cancel; a press outside it is Cancel. It goes with the screen (`screen.rs`'s `show_screen`), as its answers are only read while that is open.

## Public API

- `CharacterSelectPlugin`. Nothing else: others talk to it through `common::CharacterSelect` and `common::CharacterChoice`.

## Depends on

- `common` (`CharacterSelect`, `CharacterChoice`, `LoginChoice`, `AccountEmail`, `local_date_time`), `item_art` (`ItemPicture`, `portrait_look`), `character` (`describe_listed`), `widgets` (full-screen layer, dialog, buttons with `ButtonStyle::Danger`, filling scroll area, `UiId`), `shared::protocol`, `dom`.

## Used by

- Nothing directly.

## Notes

- Every login reaches it, guests and single player too (only Continue goes straight in). A guest's server offers no "+" while they have their one character, and offers it again once it is deleted.
- Widget ids: `character_select/character.<n>` (in the grid's order, latest first), `/new`, `/play`, `/delete`, `/cancel`, `/change_user`, `/link_discord`, `/discord`, `/discord_failed`, and the requester's `/really_delete` and `/keep`.
- Pictures are to one scale: `item_art`'s portrait draws every kind with its frame at its usual height (`Frame::usual_height`), the tallest playable kind filling 85% of the picture's height, feet on the floor.
- Health and Mana aren't shown: their most is worked out on joining, from playtime the client isn't told. Speed isn't either, as it goes by what is carried.
