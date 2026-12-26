# client: notices

Short notices that go by themselves (a snackbar), at the top middle of the window, under the bar of timed effects (`effect_bar`) and any progress bars (`progress`). For now "Found: <kind>" when the server says the player has found a poi in the wilderness, "Locked" when a door the player tried is locked (`DoorRefused` with `locked`), and "Picked 3 × Roseroot" ("Picked Roseroot" for one) after a harvest (`PickNews::Picked`, named from `common::HerbTable`; `PickedFruit`, from `shared::fruit::Fruits`; `PickedVegetable`, from `shared::vegetable::Vegetables`; `PickedFungus`, from `shared::fungus::Fungi`), and what a run of Alchemy made, "Made 2 Rare potions", "Made Rare Paste", "The process failed" or "The mix came to nothing", with ": 3 more to go" while runs are left (`Landed::Alchemy`), and each Press Juice pressing, "Pressed 690 ml of juice" (`Landed::Juiced`), a cask set fermenting, "Fermenting: ready in 36 days" (`Landed::Fermented`), and "<cask> turns to vinegar soon" (`ServerMessage::VinegarSoon`, once, in an opened drink's last tenth), and a shot stopped by a shield (`Landed::Blocked`, shields plan PR 4): "Your shield stopped it" (a mob's shot on the player) or "Stopped by a shield" (the player's on a mob), and traps (traps plan PR 7): "Set a Common trap" ("..., loaded with 12 arrows" for an arrow trap) or why not (`Landed::TrapSet`), "Disarmed it", "You failed to disarm it", "You set it off!" (`Landed::Disarmed`), and what other modules ask for (`Notify`). Not for anything that needs an answer (that is a dialog).

## Files

- `crates/client/src/notices/mod.rs`: `NoticesPlugin`; `NOTICES` (the notice as markup: `notices/row`, a row across the window 72 down, below `effect_bar`, `inert` and hidden, holding a parchment `panel` with `notices/words`), `spawn_notice` (Startup: the document, on `dom::top_strip()`), `below_bars` (the row's `top` 72 plus `common::ProgressStack`, sliding with the bars), `show_notices` (Update, through `Dom`: `ServerMessage::PoiFound` or a locked `DoorRefused` sets the words and shows the row for `SHOWN_FOR` (4 s), the newest in place of any showing), `found` (what the notice says, the kind in words), `picked` (a harvest's words), `traps.rs` (`Notify`, `trap_words`: setting's and disarming's words), what came of taming (`Landed::Tamed`, worded from `companion.ftl` through `common::Wording`), `picked_fungus` (a fungus named as known, `common::fungus_key_name`: "Picked 2 × Unknown mushroom"; "Picked 2 × Morel, and learned its name" when `PickNews::PickedFungus::named`, as the sheet that knows it may come after). `broken.rs`: "Broken: <name>" when something worn or held breaks.
- `crates/client/src/notices/gates.rs`: `gate_words`: "This gate is dark", "You learnt a new rune", how relighting ended and the inn's door tried with no gate on the Astrolabe (`GateNews`), and "New quest: The Broken Gates" (`InnNews::Began`); never the rune itself, which no font may draw.
- `cant_abandon` (in `mod.rs`): why Abandon was refused in a fight (`QuestNews::Refused` with `QuestRefusal::Fighting`; the other refusals show in `talk`).

## Public API

- `NoticesPlugin`.
- `Notify(String)` (message): a notice another module asks for (`traps`: "No trap you know of there").

## Depends on

- `common` (`words`, `HerbTable`, `ProgressStack`, `SoundCue`: each notice shown sends `ui.notice`, for `sfx`), `connection` (`FromServer`), `dom` (`Template`, `Dom`, `document`), `quests` (`or_partly`, `inn_title`), `shared::protocol`.

## Used by

- `traps`, `trade` (`Notify`).

## Notes

- The notice takes no clicks (its row is `inert`, and the document's own node isn't an element), so it never gets in the way of the map under it.
- A document spawned on its own (`document`) is laid out by the node it is given: here `dom::top_strip()`, as wide as the window and stacked, so the row placed in it is as wide as the window. Left as a row, the form in it has no width and the notice sits off the left edge.
- The server sends `PoiFound` once per poi, the first time the character finds it, and never for towns, which everyone knows of.
