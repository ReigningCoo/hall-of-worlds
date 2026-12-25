# client: jewellery

The Jewellery panel (jewellery plan PR 4, owner 2026-12-01; on `craft_panel`, as the Tailoring and Cooking panels): opened by the Jewellery ability, a moving panel with two tabs. Make: the eight tools (Crucible, Draw Plate, Jeweller's Hammer, Pliers, Blowpipe, Graver, Burnisher, the Lapidary Wheel's Lap; pale until their sub-skills are known, the Lap offered at a Lapidary Wheel before Gem Cutting is known, outlined red when not to hand, else in the quality of the one used) along the top as octagons, dragged into the top or bottom row of steps (or clicked onto the end of the top row), a Blowpipe or Pliers step clicked to become the join over both rows (clicked again, a step again). Each step's boxes take carried ingots, blanks, rough gems, rings and necklaces (what a row works, one a row, in its own steps before the join), a leather cord (the top row's piece with no steps of its own: in the join's box), cut stones (at most eight), an abrasive (only the Lap's, carried or in a Lapidary Wheel's storage) and a potion (only a Burnisher's); the Lap's cut is a dropdown under the steps. With a design the rows make a ring or necklace or its blanks; without one a rough gem is cut, or a piece's stones reset by a lone Burnisher. What one run makes is shown at its least quality with its chance and the beyond-skill note, by the server's own check (`Inventory::check_jewellery`); Start sends `ClientMessage::Jewellery`, and gold fills along the steps as each run winds up. Designs (owner's name): the foundations' drafts tab for `recipe::Craft::Jewellery`. Not the rules (`shared::jewellery`) nor the server's side (`connections/jewellery.rs`). Native and web.

## Files

- `crates/client/src/jewellery/mod.rs`: `JewelleryPlugin`, `OpenJewellery`, the module list.
- `bench.rs`: `Kind` (Metal, Blank, Cord, Rough, Piece, Gem, Abrasive, Potion; `is_piece`), `Station` (a tool, its `Row` and its `Inputs`), `Bench` (resource: the document, the steps in the rules' order, the design, the Lap's `cut`, the count, `Running`, each step's seconds (`spans`), what the last run made); `has`, `tools`, `clear`, `all`, `piece_of` (a row's piece, before the join; for the top row else the join's cord), `keep_to_hand`. Kept when the panel closes.
- `lanes.rs`: the two rows: `insert` (`(Row, n)`: nth among a row's drawn steps; none past the join in the bottom row), `push` (a click), `drawn_in`, `at_end` (whether a step let go there goes at its row's end: the bottom row's is before the join), `shift` (a join moved becomes a step), `remove`, `toggle_join`, the steps kept in `split`'s order (top before the join, bottom, the join, top after); `Layout` and `Cell` (each step's column, row and height, the rows' end places; the join after both rows' own steps, a place left for another bottom step).
- `here.rs`: `ShopNow` (the bench faced: Jeweller's Bench with its tools, Lapidary Wheel with its storage, or Forge; a town's virtual benches by its Jeweller and Gem Cutter (`dungeon.buildings`); `Heat`; `jewelshop()`, `bench_at`), `Shop` kept by `keep_shop` the way the server's `connections/jewellery/shop.rs` finds it (a lit furnace, a campfire within 2 cells a flame; away, a lit fire faced).
- `checker.rs`: `Checker` (carried, sheet, shop; `check`, `changed`).
- `limits.rs`: `MOST_BOXES` (6), `MOST_GEMS` (8), `to_hand` (carried, or the wheel's storage), `kind_of`, `station_ok`, `bench_ok` (one piece a row, none in or after the join, one abrasive at the Lap, one potion at a Burnisher), `has_room`, `tip`.
- `spaces.rs`: `Place` (`Draft`, `Input(step, n)`), `box_at` (what is dropped on the design's space goes into the first step's next free box), `Sources`, `places`, `in_place`, `fits`, `drop_in`, `put`, `swap_fits`, `swap_boxes`, `SpaceIcons` (the design's scroll, gems, and each tool drawn as an icon: only the Lap's stone wheel, the rest drawn as their items (`item_art`'s pictures, PR 5); `of`).
- `order.rs`: `Unready::{NoSteps, Refused}`, `Bench::order` (each row's piece, the cut stones, the abrasive, the cut while the Lap is on the rows, a potion), `checked_order`, `check`, `most_runs` (once for anything used up whole; else as many as the ingots' metal and the potions give, each by its own roll (`craft_panel::runs_in_a_row`)).
- `tools.rs`: `COLUMN`, `FORM`, `does_id` (`jewellery-does-*` in `craft.ftl`), `step_look`, `locked_why`, `locked_look`, `used_quality` (`Inventory::jewel_tool`), `step_name`, `id`.
- `rows.rs`: `draw_rows` (the tools, and the rows as a grid: steps with their boxes, a join two rows tall, each row's end place, the top one's showing what the last run made), `ToolRow`, `StepRow`, `ToolNode`, `StepNode` (its index and row), `EndNode`, `SpaceNode`.
- `places.rs`: `Places::insert_at` (the row nearer the point by the end places, then the steps of that row, a join in both, left of it; the step moved left out).
- `drag.rs`: `press_bench` and `drop_on_bench` (`craft_panel::Presser`: clicks add a step, join or split one, empty a box or the design; drags pick up a tool, a step or a filled box; items dropped into boxes, refused with the reason in the held item's tip), `BenchDrag`, `BenchAim` (`end`: the row's end place a step would go to, gold).
- `fit.rs`: `fit_side` (the side below once the rows are wider than 480).
- `side.rs`: the Worker (`craft_panel::Workers`, companions' home plan PR 12b: with a hireling chosen, Start shows it the order as `Task`, `work_ask`); `CUTS` (the Lap's dropdown), `answer_panel` (the cut; Start sends the order and keeps what one run makes and its steps' seconds; Stop; Clear; the count), `show_side` (where, the buttons, the product, its name and chance or why not; the cut while the Lap is on the rows; what the design takes and `beyond_words` by Jewellery), `ProductSlot`.
- `words.rs`: `products` (the cut stone, the piece reset, each row's blank, or the finished piece, at the least quality), `product_name`, `chance_words` (capped at 100%), `needs_words`, `GLOW` (gold).
- `refusals.rs`: `unready_words` (every `JewelOrderRefused` and `JewelRefused` in words).
- `run.rs`: `follow_run` (`Landed::Jewellery`: what it made shown at the rolled quality), `step_seconds` (`run_seconds` step by step), `show_fill`.
- `markup.rs`: `JEWELLERY` (tabs Make and Designs, `tools`, `steps`, `where`, `lap_row` / `cut`, `needs`, `beyond`, the side, `book_page`), `WORDS`, `AT_BENCH`, `AT_WHEEL`, `AT_FORGE`, `IN_TOWN`, `AWAY`.
- `open.rs`: `open_panel` (with `inventory::OpenCharacter`), `bind_panel`, `notice_closed`, `tell_open`.
- `designs/`: as Tailoring's (`Designs`, `TABS`, `kinds`: rings and necklaces, `DesignsPage`; `markup.rs` with the form `jewel_designs`, apart from Tailoring's `designs`; `show.rs`; `answer.rs`: Use lays out a ring's or necklace's usual steps on empty rows, a necklace's Blowpipe as the join).
- `debug_api.rs` (debug API only): `client.jewellery`.

## Public API

- `JewelleryPlugin`.
- `OpenJewellery` (message): opens the panel, or closes it if open (`abilities`, on using Jewellery).

## Depends on

- `craft_panel` (the macros, tools, steps, spaces, input boxes, presses, the side, the run, drafts), `inventory` (`Carried`, `OpenCharacter`), `character` (`CharacterSheet`), `player` (`Player`), `common` (`BenchHere`, `Benches`, `CurrentDungeon`, `Facing`, `SpotPosition`, `GameView`, `HeldRefusal`, `OpenPanels`, `OwnAbility`, `Session`, `Wording`, `UiPointer`, `TouchGesture`, `PointerSystems`), `connection`, `dom`, `widgets`; shared `jewellery`, `craft`, `recipe` (`Craft::Jewellery`), `crafting_bench` (`town_jewellers_bench`, `town_lapidary_wheel`), `campfire`, `fireplace`, `item_form` (`Cut`), `protocol`.

## Used by

- `abilities` (`OpenJewellery`).

## Notes

- Owner's decisions (2026-12-01): two rows with joins as Cooking's; eight tools, each with its sub-skill; the designs page called "Designs"; everything that works by mouse works by touch (the shared `Presser`).
- Claude's choices: the Lap's cut a dropdown under the steps (as Tailoring's loom); a row's piece in any of its steps' boxes before the join; the abrasive only in the Lap's boxes, a potion only in a Burnisher's; Use's usual steps (a ring Crucible, Hammer, Blowpipe, Burnisher; a necklace's chain and a cast ornament joined by the Blowpipe).
- Ids: `jewellery/kit.<0..7>` (`Tool::ALL`'s order), `jewellery/step.<n>`, `jewellery/end.<0 top, 1 bottom>`, `jewellery/draft.0`, `jewellery/input.<step × 100 + n>`, `jewellery/start`, `jewellery/clear`, `jewellery/cut`, `jewellery/tabs`; the Designs tab's form `jewel_designs` (`jewel_designs/draft_kind`, `jewel_designs/draft_<option>`, `jewel_designs/name_box`, `jewel_designs/write`, `jewel_designs/load.<row>`).
