# client: place_furniture

Place (woodwork plan PR 6, owner 2026-12-01): putting furniture carried as items (or lying in reach) down in the player's own room at The Way Inn, and taking back what they put there. Using the ability turns placing on (`common::ClickMode::PlaceOwn`) with a small moving panel; `dungeon_map` finds the cell under the pointer and draws the ghost. Not the rule (`shared::inn::may_place`) nor the server's side (`sites/inn/own_furniture.rs`). Native and web; clicks and taps alike.

## Files

- `crates/client/src/place_furniture/mod.rs`: `PlaceFurniturePlugin` (also inits `common::PlacingGhost`), `TogglePlacing`, `Placing` (resource: the item chosen, its facing, South at first, the panel), `AT`.
- `choose.rs`: `candidates` (furniture carried, in grid order, then lying in reach, `inventory::GroundInReach`), `next_after`, `toggle` (on with the first, or off), `keep_item` (another once the one chosen is put down or gone).
- `ghost.rs`: `make_ghost` (the chosen item's piece at `PlacingGhost::under` facing as chosen, and whether it may go there by `may_place` for the own room the player stands in; `NotYourRoom` anywhere else).
- `clicks.rs`: `place_or_lift` (`FurnitureClicked` in Place Mode: on the ghost's cell where it fits, `FurnitureAsk::Place`; elsewhere on a piece, `FurnitureAsk::Lift`, which the server grants only for this character's own).
- `panel.rs`: `open_panel`, `stop` (back to `ClickMode::Normal`, panel closed), `clockwise`, `close_on_escape`, `answer_panel` (Turn a quarter clockwise, Next piece, Done or close), `show_panel` (the piece's name, or "No furniture"; why it can't go there (`PlaceRefused::words`) or how to place and take back), `stop_off_map` (leaving the map, or another click mode, stops it).
- `debug_api.rs` (debug API only): `client.place`.
- `markup.rs`: `PLACE` (form `place`: `panel`, `item`, `words`, `turn`, `next`, `done`).
- `crates/client/src/place_furniture/fab.rs` (FAB menu plan PR 3): Take back on furniture in the player's own Way Inn room while they are in it (`own_room_at`), sending `FurnitureAsk::Lift`; the server checks it. Turning a piece once down is not built (no ask for it).

## Public API

- `PlaceFurniturePlugin`.
- `TogglePlacing` (message): turns placing on, or off if on (`abilities`, on using Place).

## Depends on

- `common` (`ClickMode`, `PlacingGhost`, `FurnitureClicked`, `CurrentDungeon`, `SpotPosition`, `GameView`, `PointerSystems`), `inventory` (`Carried`, `GroundInReach`), `player` (`Player`), `connection` (`ToServer`), `dom`; shared `inn` (`may_place`, `own_room_at`, `PlaceRefused`), `furniture` (`FurnitureForm::piece`), `door` (`Side`), `protocol` (`BenchAsk::Own`, `FurnitureAsk`, `LevelKind`).

## Used by

- `abilities` (`TogglePlacing`); `dungeon_map` reads and draws `common::PlacingGhost`.

## Notes

- Claude's choices: the panel's Turn and Next rather than keys or right-click, so fingers work the same; a click on a piece always asks to take it back (the server refuses others' and the room's own); the ghost a plain box with its front marked rather than the piece's model.
