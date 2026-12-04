# client: pottery

The Pottery panel (glass and pottery plan PR 5, owner 2026-12-01; on `craft_panel`, as the Leatherwork and Smithing panels): opened by the Pottery ability, a moving panel with two tabs. Pottery: the five tools (`shared::pottery::Tool::ALL`: Wedging Wire, the Potter's Wheel's own wheel, Turning Tool, Glaze Mop, the Kiln's own firing) along the top as octagons, dragged or clicked down into one row of steps, each step's boxes taking carried clay stock, Sand or Grog, a Greenware work piece, a glaze (a pot of glaze, Ash or Salt) and a colourant. Always with a form from the Forms tab: forming's tools (`PotJob::Form`) throw it into Greenware; a row with the Kiln (`PotJob::Fire`: the Kiln; the Kiln, Glaze Mop and Kiln to glaze; the Kiln twice for salt, `Firing::route`) fires the Greenware into the pot. What one run makes (the Greenware, or the fired pot with its glaze kept as `Item::finish`) is shown at its least quality with its chance and the beyond-skill note, by the server's own check (`Inventory::check_pottery`); Start sends `ClientMessage::Pottery`, and colour fills along the steps as each run winds up. Forms (owner's name for the designs page): the foundations' drafts tab with Pottery's words. Not the rules (`shared::pottery`) nor the server's side (`connections/glass_pottery/`). Native and web.

## Files

- `crates/client/src/pottery/mod.rs`: `PotteryPlugin`, `OpenPottery`, the module list.
- `bench.rs`: `Kind` (Clay, Sand, Grog, Greenware, Glaze, Colourant), `Station` (a `Tool` and its `craft_panel::Inputs`), `Bench` (resource: the panel's document, the steps, the form (`Draft` and its name), the count, `Running`, each step's seconds for the fill (`spans`), what the last run made); `tools`, `fires` (a Kiln or Glaze Mop on the row), `clear`, `insert`, `shift`, `remove` (the form goes with the last step), `all` of a kind in step order, `stacks`, `keep_to_hand`. Kept when the panel closes.
- `here.rs`: `ShopNow` (the Potter's Wheel or Kiln faced: its cell, the wheel's tools, `wheel`, `kiln`, `lit` from `common::Benches`; a town's virtual ones by `town_potters_wheel` / `town_kiln`, always lit; `potshop()` as the rules take it), `Shop` (resource) kept by `keep_shop` while the panel is open, found by `ShopHere` the way the server's `connections/glass_pottery/shop.rs` finds it.
- `checker.rs`: `Checker` (system param: carried, sheet, shop; `check`, `changed`).
- `limits.rs`: `MOST_BOXES` (3 a step), at most one of each kind and one temper (Sand or Grog) on the row; `to_hand` (carried only, the server's rule), `kind_of_item`, `kind_of` (with the refusal), `station_ok`, `bench_ok`, `has_room`, `tip` (`pottery.ftl`).
- `spaces.rs`: `Place` (`Draft`, first among the first step's spaces, or `Input(step, n)`), `places`, `in_place`, `fits`, `drop_in`, `put` (emptying the form's space takes it off), `swap_fits`, `swap_boxes`, `SpaceIcons` (the form's scroll, an amphora).
- `order.rs`: `Unready::{NoSteps, NoForm, NoClay, NoGreenware, OtherInputs, Refused}`, `MOST_RUNS`, `Bench::order` (a firing's row: `Fire` of the first Greenware with the glaze and colourant; else `Form` of the first clay with all of its temper's kind carried), `check` (`Inventory::check_pottery` at the shop), `most_runs` (a firing once; a forming as long as its clay and temper last), `settle` (a forming's temper brought down to a run's, `ClayUse::temper`, before sending: the server checks every run against it).
- `tools.rs`: `COLUMN`, `FORM`, `does_id` (`pottery-does-*` in `craft.ftl`), `StepIcons` (the wheel's `delapouite/stone-wheel`, the kiln's `delapouite/furnace`; carried tools draw their item pictures), `step_look`, `locked_why` (the wheel away from a Potter's Wheel, the kiln away from a Kiln, a carried tool's sub-skill not known yet), `locked_look`, `used_quality` (by `Inventory::pot_tool`), `step_name`, `id`.
- `rows.rs`: `draw_rows` (both canvases again when the row, what is carried, the skills, the workshop or a drag's aim changes), `ToolRow`, `StepRow`, `ToolNode`, `StepNode`, `EndNode`, `SpaceNode`.
- `drag.rs`: `press_bench` and `drop_on_bench` as the Leatherwork panel's (`craft_panel::Presser`: clicks and taps add a step or empty a box or the form; drags pick up a step's tool, a step or a filled box; items from the Inventory dropped into boxes, refused with the reason in the held item's tip), `BenchDrag`, `BenchAim`, `Dragging`, `BenchSpots`, `Places`.
- `fit.rs`: `fit_side` (the side below the steps once the row is wider than 480).
- `side.rs`: `answer_panel` (Start settles and sends the order and keeps what one run makes and its steps' seconds; Stop `CancelAbility`; Clear; the count's buttons), `show_side` (the words, where the player works, the buttons, the product's frame, its name, the chance or why not; what the form takes, `craft_panel::beyond_words` by Pottery), `where_id`, `ProductSlot`.
- `words.rs`: `product_item` (a forming's Greenware by `pottery::form`, a firing's pot by `pottery::fire`, at the least quality), `planned`, `product_name`, `chance_words`, `needs_words` (turned or not, refractory, a vessel glazed or porous), `GLOW`.
- `refusals.rs`: `unready_words` (the panel's reasons and every `PotOrderRefused`, `FormRefused` and `FireRefused` in words).
- `run.rs`: `follow_run` (`AbilityStarted` and `AbilityLanded` of Pottery: what it made (`Crafted::Made`) shown in the end place at the rolled quality), `step_seconds` (each tool's `Tool::seconds`, a firing's drying on its first step), `show_fill`.
- `markup.rs`: `POTTERY` (`pottery/panel`, tabs Pottery and Forms, `design_page` with `words`, the canvases `tools` and `steps`, `where`, `needs`, `beyond`, the side's `start`, count buttons, `clear`, `product`, `product_name`, `chance`; `book_page`).
- `open.rs`: `open_panel` (with `inventory::OpenCharacter`), `bind_panel`, `notice_closed`, `tell_open` (`common::OpenPanels`).
- `forms/`: `mod.rs` (`Forms`: the tab, the book's document, the `craft_panel::DraftWriter` kept to the clay bodies and clay vessels (`only`), the forms listed, the removal asked about; `TABS`, `kinds` (every kind in `pottery::PRODUCTS`), `FormsPage`); `markup.rs` (`FORMS_BOOK`, form `pot_forms`); `show.rs` (`spawn_book`, `show_forms`, the heading "Write a form"); `answer.rs` (`answer_forms`: Write sends `RecipeAsk::WriteDraft` for `recipe::Craft::Pottery`, the star, Use (`use_form`: the form on the bench, with the Wedging Wire, wheel and (for what is turned) Turning Tool when the row is empty; back to the Pottery tab), Remove asked first).
- `debug_api.rs` (debug API only): `client.pottery`.
- Words: `crates/shared/src/lang/en/pottery.ftl` (everything the panel writes by code), `craft.ftl` (`pottery-does-*`, the tools' tips).

## Public API

- `PotteryPlugin`.
- `OpenPottery` (message): opens the panel, or closes it if open (`abilities`, on using Pottery).

## Depends on

- `craft_panel` (the macros, tools, steps, spaces, input boxes, presses, the side, the run, drafts, `DraftWriter::only`), `inventory` (`Carried`, `OpenCharacter`), `character` (`CharacterSheet`), `common` (`BenchHere`, `Benches`, `CurrentDungeon`, `GameView`, `HeldRefusal`, `KnownItems`, `OwnAbility`, `OpenPanels`, `Session`, `Wording`, `written`, `UiPointer`, `TouchGesture`, `PointerSystems`), `connection` (`ToServer`, `FromServer`), `dom`, `widgets`; shared `pottery`, `clay` (`BODIES`), `craft`, `recipe` (`Craft::Pottery`), `crafting_bench` (`Craft::PottersWheel`, `Craft::Kiln`, `town_potters_wheel`, `town_kiln`), `herb` (skill values), `lang`, `protocol`.

## Used by

- `abilities` (`OpenPottery`).

## Notes

- Owner's decisions (2026-12-01): one row of steps; five tools, each with its sub-skill; the designs page called "Forms"; nothing waits (drying is the first firing's); everything that works by mouse works by touch (the shared `Presser`).
- Claude's choices: the wheel and kiln are never locked by their sub-skills (Throwing and Firing come by practice at their benches), only away from them; an unlit Kiln still unlocks the kiln step and says it isn't lit; a row with the Kiln or Glaze Mop fires, else it forms; any step's boxes take any input (read in step order), but forming's inputs on a firing's row (or the other way) are refused as `OtherInputs`; the order sends a run's temper (`settle`); Use on an empty row lays out the form's forming steps (firing's are dragged, as the glaze decides them); the Forms writer's material and vessel dropdowns are kept to clay (`DraftWriter::only`, added to `craft_panel` for this).
- Box refusals (`craft_panel::Refusal`, a `&'static str` shared by every panel) stay in code; everything else the panel writes is in `pottery.ftl`.
- Ids: `pottery/kit.<0..4>` (top row, in `Tool::ALL`'s order), `pottery/step.<n>`, `pottery/end.0`, `pottery/draft.0`, `pottery/input.<step × 100 + n>`, `pottery/start`, `pottery/clear`, `pottery/tabs`; the Forms tab's form `pot_forms` (`pot_forms/draft_kind`, `pot_forms/draft_<option>`, `pot_forms/name_box`, `pot_forms/write`, `pot_forms/load.<row>` (Use), `pot_forms/favourite.<row>`, `pot_forms/remove.<row>`, `pot_forms/really_remove`; not `forms`, so it never shares ids with the Glassblowing panel's `glass_forms`).
