# shared: woodwork

Woodwork (woodwork plan, owner 2026-12-01; its 10 PRs are in the Crafting chats' notes, `woodwork-plan.md`): one row of steps, as Alchemy's, each step with one of seven tools, each tool with its own sub-skill under `crafting/woodwork`. PR 1 gave the tools and their sub-skills; PR 2 the rules, on `shared::craft`: processing logs into wood stock, green wood seasoning, what is made from a draft (all-wood things only for now), which tool decides which option, the order both sides check, its chance and quality, and the finished item. The server's side is PR 3, the panel PR 4. The Workbench that holds the tools and has the Lathe is `crafting_bench`'s (`Craft::Workbench`).

## Files

- `crates/shared/src/woodwork.rs`: the module list and re-exports. Tests in `woodwork/tests.rs` (tools), `processing_tests.rs` (blanks, seasoning, processing) and `making_tests.rs` (making).
- `woodwork/tool.rs`: `Tool`, the sub-skills' paths, `MALLET`, `is_mallet`.
- `woodwork/blank.rs`: `Blank`, `WoodCut`.
- `woodwork/seasoning.rs`: `DAY_MINUTES`, `MM_A_DAY`, `LOG_MM`, `game_day`, `made_day`, `season_days`, `is_green`, `WoodCut::is_green`, `Item::is_green_wood`, `Item::wood_cut`.
- `woodwork/wood_piece.rs`: `new_wood_piece`, `piece_grams`, `LEAST_PIECE_GRAMS`, `kindling_pieces`, `offcuts`, `wood_of`.
- `woodwork/processing.rs`: `Processing`, `ProcessRefused`, `processing`, `process`, `Processed`, `GREEN_PERCENT`.
- `woodwork/product.rs`: `Product`, `PRODUCTS`.
- `woodwork/options.rs`: `OPTIONS`, `WOODEN_HEADS`, `tool_kind`, `head_allowed`, `request_for`.
- `woodwork/making.rs`: `Place`, `WoodStep`, `Making` (`check`, `tools`, `green`, `riven`, `at_fire_with_mallet`), `MakeRefused`, `parts_of`.
- `woodwork/plan.rs`: `plan_making`, `rolled`, `capped`, `chance_steps`, `wood_steps`, `RIVEN_STEPS`, `GREEN_STEPS`, `HARDENED_STEPS`, `AWAY_BEST`.
- `woodwork/make.rs`: `part_uses`, `make`, `Made`, `WASTE_PERCENT`.

## Public API

- `Tool::{Saw, Axe, Froe, Drawknife, Chisel, Lathe, Mallet}` (serde; new ones at the end): `ALL`, `name()`, `sub_skill()` (Sawing, Hewing, Riving, Shaving, Carving, Turning, Joinery), `item()` (its kind: `ItemKind::Saw`, `Axe`, `Froe`, `Drawknife`, `Chisel`, `Hammer`; `None` for the Lathe, a Workbench's own), `of_item(item)` (the tool an item serves as: the four new kinds themselves, any one-handed axe the Axe by `woodcutting::HeldAxe`, blunt weapons' Mallet the Mallet), `index()`.
- `WOODWORK`, `SAWING`, `HEWING`, `RIVING`, `SHAVING`, `CARVING`, `TURNING`, `JOINERY`: the paths. `MALLET` ("Mallet", `blunt::table`'s hammer row), `is_mallet(item)`.
- Blanks: `Blank::{Board, Stave, Billet, Shaft}` (`ALL`, `word` for names: a Board is still "Plank", `riven` (all but Board), `thickness_mm` 25, 40, 80, 10, `usual_grams` 3000, 2000, 1500, 500). `WoodCut { blank, green_day }` on `StockForm::wood`; a plank without one (shop planks, older saves) is a seasoned Board (`Item::wood_cut`).
- Seasoning (owner: green from own logs, seasoned in shops): `LogForm::green_day` and `WoodCut::green_day` keep the game day it was cut (`game_day(minute)`, `made_day(made_at)`; `woodcutting::new_log` sets it from `made_at`); `season_days(thickness)` (a day a `MM_A_DAY` 5 mm: a plank 5, a stave 8, a log 60), `is_green(day, thickness, today)`, `Item::is_green_wood(today)`. Never saved as green or seasoned: worked out from today.
- Processing (one step, no draft): `processing(tool, input, rive_into) -> Result<Processing::{Saw, Rive(Blank), Shave}, ProcessRefused::{NotProcessing, WrongInput}>`: a Saw saws a log into Boards, a Froe rives one into Staves (or Billets, if asked), a Drawknife shaves a Stave or Billet into Shafts. `yield_percent(root, green)`: sawing 60 + 5 a root (the ∛ of its sub-skill, 0 to 4), riving Staves 50, Billets 60, shaving 60, green wood riven or shaved `GREEN_PERCENT` 5 more. `process(processing, input, root, today, made_at, new_id) -> Option<Processed { pieces, kindling }>`: pieces of the usual weight (`piece_grams`, a last one under `LEAST_PIECE_GRAMS` 100 g lost), keeping the input's green day while still green and its quality (Common for a log); the rest back as kindling of the wood, a piece a whole kilogram (`offcuts`). `new_wood_piece(wood, cut, grams, quality, id, made_at)`, `wood_of(item)` (a log's or wood stock's).
- Products (`PRODUCTS`, `Product::of(kind)`): only things wholly of wood (owner): self bows, crossbows with a wooden prod and stock, arrows and bolts with Blunt and Fire heads, blowgun and spear-thrower darts (by the dozen: `batch` 12), blowguns, boomerangs, spear-throwers, bolt cases, casks with wooden hoops, taps, bowls, sieves, oil presses, small boxes, clogs. `Product { kind, parts, tools, bends, wants_seasoned, batch }`: the blank each input box takes (several only with the Mallet joining them), the tools its row must have in any order, steam-bent at a fire (casks, sieves), worse from green wood (joinery, casks, bows). `wants_riven()` (made from Staves or Shafts), `hardens()` (ammunition and darts: points hardened at a fire), `made_of(wood)` (clogs are footwear's plain Wood).
- Options: `OPTIONS` (`craft::OptionTable`): the Chisel decides an arrow's or bolt's ammunition (its head), the Mallet a cask's size; a product's wood is always its parts'. `WOODEN_HEADS` (Blunt, Fire), `head_allowed(draft)`, `request_for(draft, product, used)`: the draft's request cut down to what the tools used decided, ammunition not kept a whole one with a Blunt head. `tool_kind(tool)` (its item's kind, none for the Lathe).
- Making: `Making { draft, steps: [WoodStep { tool, quality }], parts: [&Item], finish: Option<craft::Quench>, toast: cask::Toast, place: Place { workbench, fire }, today }`. `check() -> Result<&Product, MakeRefused>`: refuses kinds not made (`NotMade`), an unfit draft, the Lathe away from a Workbench, a tool missing from the row, bending or toasting with no fire, the wrong number of parts or a part not its blank, a metal head, toasting anything but a cask, a finish of water or brine (only oil or a potion). `parts_of(kind)`.
- Chance and quality: `plan_making(making, product, skills) -> craft::Planned`: chance by `chance_steps` (the row's steps, the finish one more) and the Woodwork skill; quality from the parts' least, moved by `wood_steps` (riven +1 for what wants it, green −1 for what wants it seasoned, hardened at a fire +1), every step's sub-skill root (the Lathe's through `WorkHistory::add_bench_step`) and tool quality, 10% more at a Workbench, held to `AWAY_BEST` (Rare) away from one (owner). `rolled(planned, workbench, chance_roll, luck_roll)`: `craft::outcome`, capped likewise.
- `part_uses(making, product, work_piece) -> Result<Vec<craft::MaterialUse>, MakeRefused::TooLittle(index)>`: the product's weight (its usual make from `craft::finish_seed(work_piece)`, a batch's) shared among the parts, `WASTE_PERCENT` (25) on top. `make(making, product, uses, history, quality, wearer, work_piece, made_at, new_id) -> Result<Made { item, kindling }, craft::FinishRefused>`: a work piece of the parts' wood finished by `craft::finish` (options by `request_for`), counted by its batch, the finish applied (`Quench::apply`: a potion's weak lasting bonus), a cask's toast, offcuts back as kindling. The server takes the parts (`craft::take_material`).

## Depends on

- `craft` (sums, `Draft`, `OptionTable`, `Planned`, `WorkHistory`, `MaterialUse`, `WorkForm`, `finish`, `Quench`), `item` (`Item`, `ItemKind`, `Quality`, `MadeAt`), `item_form` (`ItemForm::Blunt`, `RollRequest`, `Field`, `try_make_item`), `woodcutting` (`HeldAxe`, `LogForm`, `new_kindling`, `KINDLING_GRAMS`), `stock` (`StockForm`, `new_item`), `cask` (`Toast`), `ranged` (`Ammo`, `AmmoMake`, `Head`), `crafting_bench` (`Craft`), `herb` (skill values), `skill`, `material`, `creature`, `id`, `rng`, `serde`.

## Used by

- `crafting_bench` (`Craft::takes_item`, `new_tool`), `shop` (`give_stock_form`'s Mallet), `stock` (`WoodCut` on `StockForm`), `woodcutting` (`made_day` for new logs).

## Notes

- The Mallet is blunt weapons' Mallet rather than a new item (found on re-checking the plan against blunt weapons, already merged): a carpenter's Hammer is always one. The Axe is any one-handed axe, as Cooking's Knife is any knife.
- The Lathe is no item, so its step's sub-skill is kept by its bench (`craft::WorkHistory::bench_roots`) and it decides no option.
- Left out here: items needing metal parts (metal heads, iron hoops, steel prods, fittings, hafts) wait for Smithing (PR 9); furniture is PR 6; blunt weapons' and shields' wooden forms PRs 7 and 8. Throwing clubs are blunt clubs now, so they are PR 7's.
- Claude's first guesses for the owner to tune: yields, seasoning days, the blanks' weights, each product's parts and tools, the wood's quality steps, waste, toasting's speed.
- Sub-skills aren't learned or practised yet: the server's side is PR 3.
