# client: butcher

Bodies and butchering them on the client (action feedback plan PR 5, `shared::butchery`; the server's side is PR 4: `corpses`, `connections/butcher.rs`; bodies of every kind as loot, combat feedback plan PR 6): every body on the player's level drawn as the creature's own model lying on its side, with no base (plainly no longer a target), named "Dead wolf" or "Dead goblin" when pointed at; one seen to die collapses "strings cut" from its own token (dressed as it was) and lies there; a body or a bag that goes shrinks into the ground over half a second; a click or tap walks into reach and opens the Character panel when it holds things (they lie in reach as a bag's) and the Butcher panel when it has parts, every part left in the colour of the quality this player would take it at, those beyond them red and not to be taken, with a progress bar while one is taken (owner, 2026-11-28). Not the rules or what parts there are (`shared::butchery`), nor the items taken (`inventory`, `item_art`). Native and web.

## Files

- `crates/client/src/butcher/mod.rs`: `ButcherPlugin`, `AT` (where the panel opens: right of the middle, so the player and the corpse stay in view).
- `corpses.rs`: `Corpse` (on a body's token: the dead's id), `Corpses` (id to token and `CorpseLook`, as `ButcherNews::Corpses` last listed them; forgotten on `Welcome`, `EnterLevel`, `EnterHall`, `OnWorldMap`), `read_corpses` (tokens not `standing`, `Clickable`, `HoverName`, `Facing` and the bare model from `item_art::character_look_at` / `CreatureModels`; a fallen token with the same id taken as the body instead; one only holding more or less (`loot`, `parts`) kept; one gone gets `common::Vanishing`), `dead_name`. A void creature's (`CorpseLook::void`) is given `common::VoidSkin`, is never `Clickable`, is offered nothing in the menu of choices (`fab.rs`), and once gone fades out instead of shrinking (`common::Vanishing::body`).
- `fallen.rs`: `keep_as_body` (a `common::Fallen` token made the body told: `Corpse`, its place, `Clickable`, its name), `keep_fallen` (fallen tokens taking the place of a body drawn before they fell, or vanishing after `UNCLAIMED_SECONDS`, 3, with none told: someone who left nothing), `vanish` (bodies done vanishing despawned; fallen ones not yet bodies forgotten on another map).
- One alive in a snare (`CorpseLook::alive`) is `corpses::Snared`: "Snared hare", left standing by `lay_down` until told of dead, when it is drawn again lying.
- `lying.rs`: `lying_of` (raise, sideways move, thickness and `sink` of a model laid on its right side, from `ModelMeshes::span`), `lay_down` (puts `common::Lying` on each body once its model is built, a fallen one's `fell` its time of death so it collapses; also on a knocked-out companion's token, `common::KnockedOut`, collapsing if it was seen standing; a snake's `flat`, as `animation` turns it over). What lies on its belly is as high as `Rig::flat_height`.
- `open.rs`: `CorpseClicked` (message, for the debug API), `Heading` (the body walked to and what to open there, `Opens`: a click both, the menu one), `open_or_walk`, `change_of_mind`, `follow_click` (`view3d::ClickedToken` on a body: open at once within `shared::ground::in_reach`, as a bag, turning to it; else `TravelTo` its cell), `open_on_arrival` (`PostUpdate`), `open_body` (`inventory::OpenCharacter` when it holds things, the Butcher panel when it has parts).
- `fab.rs` (FAB menu plan PR 2): `find_corpses` (a body's token at the menu's point is `FabCategory::Corpse`), `offer_corpse` (Butcher and Open, greyed with no parts or nothing in it, out of reach beyond `ground::in_reach`), `take_chosen` (opens only that panel, walking to the body first by `open::open_or_walk`).
- `markup.rs`: `BUTCHER` (`butcher/panel` moveable, titled by the corpse's name; `waiting`, `empty`, `scroll` holding the `parts` table; the `part` row template: `name.N` on a dark `span.tip` strip so every quality's colour reads, `weight.N`, `take.N`).
- `panel.rs`: `ButcherPanel` (one open: corpse, document, parts as told and as shown), `open_panel` (sends `ButcherAsk::Look`), `read_parts` (`ButcherNews::Parts`), `show_parts` (rows again when they change, Take disabled when `Taking::Beyond`), `answer_panel` (Take sends `ButcherAsk::Take`), `look_again` (asks again every `LOOK_EVERY`, 2 s, so parts others take go too: the server only tells the taker), `weight`.
- `colours.rs`: `colour_of` (`common::quality_colour`, red when beyond), `colour_rows` (`PostUpdate` after `dom::BuildDocuments`: markup has no colours, so each row's words are coloured here, only changes written).
- `bar.rs`: `show_bar` (`progress`'s bar under key `"butcher"`: "Butchering Wolf Pelt" timed from `ButcherNews::Started`'s ticks, finished on `Taken`, called off on a part's `Refused`).
- `close.rs`: `close_on_escape` (`PreUpdate`, before `dom`), `close_when_left` (close button, out of reach, off a level, the corpse gone from `Corpses` (emptied or an hour old), or `Refused` with no slot), `close_panel`.
- `debug_api.rs` (debug API only): `client.corpses {kill?, click?, take?}`.

## Public API

- `ButcherPlugin`. Corpses lie down through `common::Lying` (`view3d` draws it).

## Depends on

- `common` (`Lying`, `Fallen`, `Vanishing`, `Clickable`, `HoverName`, `Facing`, `FaceTowards`, `MapPosition`, `SmoothPosition`, `SpotPosition`, `Token`, `TokenModel`, `ModelMaterial`, `ClickMode`, `PlayerSize`, `GameView`, `ProgressAsk`, `ProgressFill`, `quality_colour`, `FabSystems`), `connection` (`FromServer`, `ToServer`), `inventory` (`OpenCharacter`), `item_art` (`CreatureModels`, `character_look_at`), `view3d` (`ClickedToken`, `View3dSystems`, `MODEL_SCALE`, `TOKEN_HALF_THICKNESS`), `player` (`Player`, `Arrived`, `TakeStep`, `Walking`, `TravelTo`, `PlayerSystems`), `dom`, `widgets` (`UiId`), `shared::butchery`, `shared::ground::in_reach`, `shared::protocol` (`ButcherAsk`, `ButcherNews`, `CorpseLook`).

## Used by

- Nothing directly.

## Notes

- Bodies aren't `common::Other`, so `target` never targets them (right click, long press, Tab) and `entities` knows nothing of them once fallen; `hover` names them by their `HoverName`.
- A dead player's body (Hard and Ironman) has a new id, so it appears without collapsing: their token went with `died: false`.
- Taking is by the Take button (a click or a tap); parts aren't items until taken, so there is nothing to drag.
