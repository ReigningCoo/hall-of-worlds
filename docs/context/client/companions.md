# client: companions

The player's orders to their own companions (companions plan PR 4, `docs/context/design/social.md`): the news of every companion they own kept in `common::companions::OwnCompanions`, Stance ▸ and Companions in the menu of choices on one, and the Companions panel listing them with their stances. Orders go to the server as `CompanionAsk`, which it checks. Not showing companions down the left or on the maps (`group`, `entities`, `minimap`), nor the Group panel's own section of them (`group`'s `companions.rs`, reading the same resource).

## Files

- `crates/client/src/companions/mod.rs`: `CompanionsPlugin`: `OwnCompanions`, `CompanionsPanel`, the `OpenCompanionsPanel` message; the rest chained in `Update`, the menu's offer in `FabSystems::Answer`.
- `companions/read.rs`: `take` (`CompanionNews::All` replaces, `Changed` replaces or adds one, `Refused` worded from `companion.ftl` by `refused_words`; `Trained` and `Report` by `tricks.rs`; PR 11's `Wage` (paid or missed) and `Left` in `companion.ftl`'s words; a hireling's work, `Work` and `Worked`, by `work.rs`'s `work_words` (PRs 12a and 12b: every other craft's runs too, `craft_words`) (companions' home plan PR 11)), `read_server` (refusals, training's ends, pets' reports, wages and leaving said as a `notices::Notify`; the training bar ended), `forget_when_gone` (logging out or losing the connection: told again on logging in).
- `companions/fab.rs`: `offer_orders` (on `FabCategory::OwnCompanion`: Stance ▸ with every stance in `Stance::ALL`'s order, keys `companion.stance.<n>`, the one held greyed with what it does; Character, `companion.sheet` (`fab_slot::SHEET`), opening its own panel (`sheet/`); Companions, `companion.panel`, opening the panel), `stance_items`, `stance_key`, `stance_of_key`, `take_chosen` (`CompanionAsk::Stance`, or `OpenCompanionsPanel`).
- `companions/tricks.rs` (PR 9): a pet's dropdowns (`trick_options`: No trick and those known; `train_options`: Train... and the rest with their %; `trick_value`, `trick_of`), `train_bar` (Train asked opens the `companion.train` bar for `TRAIN_SECONDS`), `bar_end` (finished when a session lands, called off when broken off or refused), `trick_words` (`Trained` and `Report` in `companion.ftl`'s words), `trick_icon`.
- `companions/fab_tricks.rs` (PR 9): `offer_tricks` (Tricks ▸, `fab_slot::TRICKS`, on one's own pet knowing a trick: No trick and each known, keys `companion.trick.<n>` or `.none`, the one done greyed), `trick_items`, `trick_key`, `take_trick` (`CompanionAsk::Trick`).
- `companions/loot.rs` (PR 13): Open (`companion.open`, `fab_slot::OPEN`) on one's own hireling lying knocked out (`common::KnockedOut`, `OwnCompanions`' kind), and a click or tap on its token: in a bag's reach (`shared::ground::in_reach`) turns to it and opens the Character panel (`inventory::OpenCharacter`) on its gear, which the server shows them alone as a bag where it lies; else walks to its cell (`player::TravelTo`) and opens it on `Arrived` (`Heading`, `change_of_mind`, `open_on_arrival`), as `butcher` opens a body.
- `companions/sheet/` (companions' home plan PR 8): a companion's own Character panel, one at a time. `mod.rs` (`add_systems`), `markup.rs` (`SHEET`: `companion_sheet/panel` with the `who` heading, a `tab-bar` and pages Character, Inventory (`worn` and `pack` grids, `COLUMNS` 8), Skills, Spells; `PAGES`), `state.rs` (`SheetPanel`, `OpenSheet`: who, document, the last `CompanionSheet`, both `StockGrid`s with their nodes), `open.rs` (`OpenCompanionSheet` opens it sending `CompanionAsk::Look`, closing another; its close button, leaving the game or the companion gone close it with `Unlook`), `read.rs` (`CompanionNews::Sheet` kept, the grids told, `common::companions::TheirGear` set), `show.rs` (pages written), `grids.rs` (as `crafting_bench`'s grid; `keep_still` makes its cells stay while not editable), `input.rs` (tabs), `given.rs` (`TakesGiven` on the heading).
- `companions/state.rs`: `CompanionsPanel` (the open document, its rows' companion ids, `dirty`).
- `companions/open.rs`: `open_panel` (`OpenCompanionsPanel` opens it, or raises it if open), `notice_closed` (its close button, leaving the game).
- `companions/show.rs`: `show_panel` (a row per companion: name, `what` (Pet, Hireling or Escorted, ", at the inn" when not with them, ", waiting in your room" while `Owned::waiting`), its stance in a dropdown, a hireling's script dropdown and toggles (`show_script`, PR 12) and `pay_words` (PR 11: "Morale 60, 40 copper a day + 10%", the retainer when kept, the share owed), Leave here when with them or Call when kept, greyed outside The Way Inn and for an escortee (`may_place`), Dismiss; "You have no companions."), drawn again when `OwnCompanions` changes or the player goes into or out of the inn.
- `companions/script.rs` (PR 12): `TOGGLES`, `script_options` ("Its own (X)": its job's script where its kit allows, else the one it suits; and every script, Warder too, greyed by `Kit::lacks` with its words), `script_value`, `script_of`, `toggle_on`, `toggle_ask`.
- `companions/input.rs`: `ask_of` (a row's stance chosen, unless it already holds it; a hireling's script, unless unchanged, and a toggle; a pet's trick, unless doing it; a trick to train in, opening the bar; Leave here, Call), `read_events`, Dismiss asking first (`dismiss_question`, the `asking` dialog).
- `companions/naming.rs` (PR 7): `Naming` (pets newly owned (bought, or tamed: PR 8) after the first `All` since joining, and Rename's asks, waiting in turn), `spawn_naming`, `show_naming` ("What will you call your new rabbit?" with the name it came with), `answer_naming` (OK sends `CompanionAsk::Rename` with what is typed; Cancel or Esc keeps the name).
- `companions/markup.rs`: `PANEL` (`companions/panel`, a `panel moveable`: `none`, the `list` table from the `row` template: `name`, `what`, `stance`, `script` (a `select`), `potions`, `spells`, `coins`, `hold` (checkboxes), `pay`, `trick`, `train` (a pet's, hidden for others), `leave`, `call`, `rename`, `dismiss`; the `asking` dialog with `question`, `really_dismiss`, `keep`); `NAMING` (its own `naming` document: the `dialog` with `question`, the `name` box, `cancel` and `ok`).

## Public API

- `CompanionsPlugin`. What it keeps is `common::companions::OwnCompanions` (with `OpenCompanionsPanel` to open the panel, and the stances' words, icons and dropdown lines: `stance_name`, `stance_tip`, `stance_icon`, `stance_options`, `stance_value`, `stance_of`).

## Depends on

- `common`: `companions` (above, and `TheirGear`, `OpenCompanionSheet`), `StockCell`, `GaveItem`, `TookItem`, `HeldStock`, `HeldOverGifts`, `FabMenu`, `FabCategory::OwnCompanion` (set by `entities`), `FabChosen`, `FabItem`, `FabState`, `fab_slot::STANCE`, `TRICKS`, `COMPANIONS` and `OPEN`, `KnockedOut`, `Other`, `SpotPosition`, `PlayerSize`, `FaceTowards`, `ClickMode`, `ProgressAsk`, `GameView`, `Session`, `Wording`.
- `connection`: `FromServer`, `ToServer`; `inventory`: `OpenCharacter`; `player`: `Player`, `TravelTo`, `Arrived`, `TakeStep`, `Walking`; `view3d`: `ClickedToken`; `notices`: `Notify`; `dom`: the markup, `Dom`, `UiEvent`, `UiValue`, `top_strip`; `widgets`: `UiId`.
- `shared::companion`, `shared::protocol`, `shared::lang`.

## Used by

- `group` reads `OwnCompanions` for its panel's section and writes `OpenCompanionsPanel` from its Companions button.

## Notes

- No key of its own: the panel opens from the Group panel (G) and the menu of choices on a companion.
- A hireling's script dropdown (PR 12) starts with "Its own (X)", then every script, those its kit lacks something for greyed with the reason; the toggles below it ask `CompanionAsk::Toggles` with the one changed. Rename (PR 7) asks for the name in the naming requester; the server checks it (`BadName`).
- A pet's Pack grid is what its worn tack holds (`sheet/read.rs`'s `gear_of`, companions' home plan PR 9); with none it says pets carry only in tack.
