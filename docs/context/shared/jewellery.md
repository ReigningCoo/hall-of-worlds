# shared: jewellery

Jewellery's data (jewellery plan PR 1) and rules (PR 2), on `shared::craft`: the eight tools with their sub-skills under Crafting › Jewellery and learning them by carrying a tool; steps in two rows with a join, as Cooking's; blanks and what a design needs; which step decides which option; cutting gems by hardness; setting and unsetting gems; heat; the process checked, what it takes, its chance and quality, waste and times, and what it gives. Not the benches (`crafting_bench`'s Jeweller's Bench and Lapidary Wheel), gems' hardness (`material::Material::hardness`) or the abrasives (`stock::Stock::Abrasive`). The order the server runs (PR 3): `JewelleryOrder`, `Jewelshop`, `Inventory::check_jewellery`. Plan: `docs/context/design/crafting.md`.

## Files

- `crates/shared/src/jewellery.rs`: the module list and re-exports. Tests in `jewellery/tests.rs` (PR 1's data), `jewellery/rules_tests.rs` (the rules) and `jewellery/order_tests.rs` (the order).
- `jewellery/tool.rs`: `Tool`. `skills.rs`: the sub-skills' paths. `learn.rs`: `learn_sub_skills`.
- `jewellery/step.rs`: `Row`, `JewelStep`, `tools_of`. `rows.rs`: `Rows`, `split`.
- `jewellery/blank.rs`: `Blank`. `parts.rs`: `Parts`, `Main`.
- `jewellery/options.rs`: `OPTIONS`, `request_for`, `tool_kinds`.
- `jewellery/cutting.rs`: `Cutting`, `cutting`, `abrasive_grams`, `cut_size`, `cut_gem`, `rough_of`, `is_cut`.
- `jewellery/setting.rs`: `settings_of`, `settings_mut`, `unset`, `places_for`, `set_gems`, `set_made`, `SetRefused`.
- `jewellery/work.rs`: `Heat`, `JewelWork`, `Lane`, `JewelJob`, `JewelRefused`. `check.rs`: `JewelWork::check`, `JewelWork::used`, `FINISHING_TOOLS`, `JOINING_TOOLS`. `lanes.rs`: what each row does with what is in it.
- `jewellery/uses.rs`: `JewelUses`, `uses`, `usual`, `blank_grams`, `is_cord`.
- `jewellery/plan.rs`: `plan_jewellery`, `history_before`, `row_histories`, `rolled`. `run.rs`: waste, `run_seconds`, `run_ticks`, `JEWEL_PRACTICE`. `make.rs`: `blank_piece`, `made_blanks`, `made_item`, `cut_stone`, `reset`.
- `jewellery/order.rs`: `JewelleryOrder`. `shop.rs`: `Jewelshop`, `Inventory::jewel_tool`. `order_check.rs`: `JewelChecked`, `JewelOrderRefused`, `Inventory::check_jewellery` (a finishing order is also made once at its planned quality, so a design too much for it, as five settings in Poor silver, is refused before anything is taken).

## Public API

- `Tool::{Crucible, DrawPlate, Hammer, Pliers, Blowpipe, Graver, Burnisher, Lap}` (serde; new ones at the end): `ALL`, `name()`, `sub_skill()`, `item()` (none for the Lap), `needs_heat()`, `of_item`, `index`, `waste_percent()`, `first_seconds()`. `JEWELLERY` and the eight sub-skills' paths, `SUB_SKILLS`. `learn_sub_skills(carried, skills)`.
- `JewelStep { tool, row: Row::{Top, Bottom, Join}, quality }` (`top`, `bottom`, `join`): the rows work apart until the join (Blowpipe or Pliers, `JOINING_TOOLS`); every step after it works the joined piece in the top row (`split` refuses a bottom step or a second join after it).
- `Blank::{RingBlank, Chain, TorcBlank, Mount, Charm}`: `word()`, `becomes()`, `must()` (the Crucible first, then a ring's or torc's Hammer, a chain's Draw Plate and Pliers), `may()`, `takes(tool)`, `of_strand`, `of_ornament`. Kept on a work piece as `WorkForm::jewel` ("Gold Chain").
- `Parts::of(draft)`: a ring's band; a necklace's strand (`Main::Blank` chain or torc, or `Main::Cord`, a Leather Cord) and the blank its ornament hangs from (a Mount for a pendant or amulet, a Charm); unasked a chain and no ornament.
- `OPTIONS` (the Crucible: metal and ornament; Hammer: profile, width, torc ends; Draw Plate: thickness; Pliers: links; Blowpipe: settings) and `request_for(draft, parts, used, gems)`: those kept, plus a band hammered, twisted or engraved only by its tool, a chain's length by the Pliers and a torc's by the Hammer, beast heads only with the Graver; strand and ornament as made; settings none without the Blowpipe, else as asked or one per gem (stations at least three); gems never asked.
- `cutting(abrasive, stone) -> Option<Cutting::{Normal, Slow}>` (Emery to topaz, ruby and sapphire slow, never diamond; Diamond Dust all); `abrasive_grams` (used up by size), `cut_size` (faceted a size smaller, a cabochon the same), `cut_gem(rough, cut, work, id)` (quality the least of the rough's and the work's).
- `unset(item)`, `places_for(settings, gems)`, `set_gems(item, gems)` (the first empty setting `Setting::takes`), `set_made` (a new piece's settings made round the gems given, rolled ones discarded).
- `Heat { furnace, flame }` (`serves`: the Crucible a lit Jeweller's Bench or forge, the Blowpipe any flame). `JewelWork { draft, steps, top, bottom, gems, abrasive, cut, potion, heat, bench, lapidary }::check() -> Result<JewelJob, JewelRefused>`: `JewelJob::Cut` (a rough gem in the top row, the Lap at a Lapidary Wheel, perhaps the Burnisher), `Reset` (a ring or necklace and the Burnisher alone), `Make { parts, top, bottom: Lane, metal, finishing }` (`Lane::{Empty, Cast(Blank), Blank(Blank), Cord}`; finishing when the Burnisher is the last step; gems only with the Blowpipe used, a potion only finishing).
- `uses(work, job, work_piece) -> JewelUses { top, bottom }`: each cast row's ingot by its blank's share of the usual finished item (`usual`, `blank_grams`), the row's waste on top; refused for a design that can't be kept to, more gems than settings, too little metal, or a ready blank finished into more than it weighs.
- `plan_jewellery(work, job, skills) -> craft::Planned` (one more halving for a slow cut; the Lap as the Lapidary Wheel's bench step), `rolled`.
- `waste_percent(tools)` (casting 3%, drawing and engraving 1%), `run_seconds(steps, chain, cutting, skills)` (15 to 60 s a step less twice its sub-skill's ∛, at least 5; linking a chain ×3, a slow cut ×2).
- `JewelleryOrder { steps: (Tool, Row)s, draft, top, bottom, gems, abrasive, cut, potion, bench, count }` (`named`: every carried item but the abrasive). `Jewelshop { bench, town, lapidary, storage, heat }` (`at_bench`); `Inventory::check_jewellery` takes a piece or gem (never one worn) named by a stack as its top one alone (`Item::one_off`), which is what is used up (`Inventory::take_named`). `Inventory::jewel_tool` (the bench's best, else carried, else a town's at Common; the Lap only `lapidary`). `Inventory::check_jewellery(order, shop, skills) -> Result<JewelChecked, JewelOrderRefused>` (`NoTool`, `NotCarried`, `NoAbrasive`, `Potion`, `Work(JewelRefused)`): every named item carried once, the abrasive carried or in the shop's storage (`abrasive_stored`), then `check`, `uses` rolled from the rows' pieces (`craft::roll_id`, kept as `rolls`) and `plan_jewellery`; `JewelChecked::with_work`, `links_chain`, `cutting`. `run_ticks`, `JEWEL_PRACTICE` (8, as Tailoring's).
- `made_blanks` (each row's blank when not finishing, with its own row's history from `row_histories`, its ingot's quality as `materials` and the `rolls` it was weighed by), `made_item` (the ring or necklace through `craft::finish`, a cord's leather the cord's, the gems given set, a potion's bonus), `cut_stone`, `reset` (the piece and its old gems).

## Depends on

- `craft` (sums, `WorkForm`, `WorkHistory`, `OptionTable`, `finish`, `Quench`, `MaterialUse`), `item`, `item_form` (`RollRequest` with rings' and necklaces' own options, `Setting`, `try_make_item`, `jewellery_metals`), `stock`, `material`, `crafting_bench` (`Craft::LapidaryWheel`), `herb` (skill values), `skill`, `creature`, `id`, `rng`.

## Used by

- `crafting_bench` (`JEWELLERS_BENCH_TOOLS`), `craft` (`WorkForm::jewel`), `ability` (`Ability::Jewellery`), `protocol` (`ClientMessage::Jewellery`), the server (`learn_by_carrying`, `connections/jewellery.rs`); PR 4's panel.

## Notes

- Claude's first guesses for the owner to tune: each blank's tools, abrasive grams, waste, times, the slow cut's halving and time, settings from the gems.
- A blank cast without finishing is weighed as the design would be with every tool (`usual`), so finishing later never asks for more metal (a chain for stations, no number asked, is cast for 7; `blank_grams` counts their settings as the chain's): a strand is weighed again by the rolls it was cast by. Each blank's history is its own row's.
- A ready blank worked again without finishing takes only tools new to it, each once (`JewelRefused::Reworked`), so work in several goes comes to no more than in one. A pattern-welded ingot can't be cast (`Patterned`). Tests in `blanks_tests.rs`.
- Gem Cutting is learned on first working at a Lapidary Wheel (the server's `start_jewellery`, before the order is checked, so the panel may offer the Lap there before it is known), as its Lap is no item.
