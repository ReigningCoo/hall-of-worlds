# client: butcher

Corpses and butchering them on the client (action feedback plan PR 5, `shared::butchery`; the server's side is PR 4: `corpses`, `connections/butcher.rs`): every corpse on the player's level drawn as the animal's own model lying on its side, with no base (plainly no longer a target), named "Dead wolf" when pointed at; a click or tap walks into reach and opens the Butcher panel, every part left in the colour of the quality this player would take it at, those beyond them red and not to be taken, with a progress bar while one is taken (owner, 2026-11-28). Not the rules or what parts there are (`shared::butchery`), nor the items taken (`inventory`, `item_art`). Native and web.

## Files

- `crates/client/src/butcher/mod.rs`: `ButcherPlugin`, `AT` (where the panel opens: right of the middle, so the player and the corpse stay in view).
- `corpses.rs`: `Corpse` (on a corpse's token: the dead animal's id), `Corpses` (id to token and `CorpseLook`, as `ButcherNews::Corpses` last listed them; forgotten on `Welcome`, `EnterLevel`, `EnterHall`, `OnWorldMap`), `read_corpses` (tokens with `no_base`, `Clickable`, `HoverName`, `Facing` and the bare model from `item_art::character_look_at` / `CreatureModels`), `dead_name`.
- `lying.rs`: `lying_of` (raise, sideways move and thickness of a model laid on its right side, from its skin's points), `lay_down` (puts `common::Lying` on each corpse once its model is built).
- `open.rs`: `CorpseClicked` (message, for the debug API), `Heading` (the corpse walked to), `change_of_mind`, `follow_click` (`view3d::ClickedToken` on a corpse: open at once within `shared::ground::in_reach`, as a bag, turning to it; else `TravelTo` its cell), `open_on_arrival` (`PostUpdate`).
- `markup.rs`: `BUTCHER` (`butcher/panel` moveable, titled by the corpse's name; `waiting`, `empty`, `scroll` holding the `parts` table; the `part` row template: `name.N` on a dark `span.tip` strip so every quality's colour reads, `weight.N`, `take.N`).
- `panel.rs`: `ButcherPanel` (one open: corpse, document, parts as told and as shown), `open_panel` (sends `ButcherAsk::Look`), `read_parts` (`ButcherNews::Parts`), `show_parts` (rows again when they change, Take disabled when `Taking::Beyond`), `answer_panel` (Take sends `ButcherAsk::Take`), `look_again` (asks again every `LOOK_EVERY`, 2 s, so parts others take go too: the server only tells the taker), `weight`.
- `colours.rs`: `colour_of` (`common::quality_colour`, red when beyond), `colour_rows` (`PostUpdate` after `dom::BuildDocuments`: markup has no colours, so each row's words are coloured here, only changes written).
- `bar.rs`: `show_bar` (`progress`'s bar under key `"butcher"`: "Butchering Wolf Pelt" timed from `ButcherNews::Started`'s ticks, finished on `Taken`, called off on a part's `Refused`).
- `close.rs`: `close_on_escape` (`PreUpdate`, before `dom`), `close_when_left` (close button, out of reach, off a level, the corpse gone from `Corpses` (emptied or an hour old), or `Refused` with no slot), `close_panel`.
- `debug_api.rs` (debug API only): `client.corpses {kill?, click?, take?}`.

## Public API

- `ButcherPlugin`. Corpses lie down through `common::Lying` (`view3d` draws it).

## Depends on

- `common` (`Lying`, `Clickable`, `HoverName`, `Facing`, `FaceTowards`, `MapPosition`, `SmoothPosition`, `SpotPosition`, `Token`, `TokenModel`, `ModelMaterial`, `ClickMode`, `PlayerSize`, `GameView`, `ProgressAsk`, `ProgressFill`, `quality_colour`, `PointerSystems`), `connection` (`FromServer`, `ToServer`), `item_art` (`CreatureModels`, `character_look_at`), `view3d` (`ClickedToken`, `View3dSystems`, `MODEL_SCALE`, `TOKEN_HALF_THICKNESS`), `player` (`Player`, `Arrived`, `TakeStep`, `Walking`, `TravelTo`, `PlayerSystems`), `dom`, `widgets` (`UiId`), `shared::butchery`, `shared::ground::in_reach`, `shared::protocol` (`ButcherAsk`, `ButcherNews`, `CorpseLook`).

## Used by

- Nothing directly.

## Notes

- Corpses aren't `common::Other`, so `target` never targets them (right click, long press, Tab) and `entities` knows nothing of them; `hover` names them by their `HoverName`.
- A corpse with no base would stand where the base's top would be, so `lying_of` lowers it by the base's thickness.
- Taking is by the Take button (a click or a tap); parts aren't items until taken, so there is nothing to drag.
