# shared: craft

The crafting rules every item craft builds on (crafting foundations PR 2, owner 2026-12-01): the shared sums (moved here from Alchemy, which Alchemy and Cooking now use), work pieces, drafts, which tool decides which option, the finishing step, quench liquids, quality, materials by grams plus waste, and heat for fired benches. Rules only, used by every item craft. Each craft adds its own benches (`crafting_bench::Craft`), tools with one sub-skill each, steps, blanks, option table and server; the panel is foundations PR 3 (`client: craft_panel`).

## Files

- `crates/shared/src/craft.rs`: the module list and re-exports. Tests in `craft/tests.rs` and `craft/quench_tests.rs` (quench and heat).
- `craft/sums.rs`: `CERTAIN`, `square_root_up`, `steps_allowed`, `chance`, `succeeds`, `skill_steps`, `moved`, `luck_steps`, `LUCKY_ONCE`, `LUCKY_TWICE` (moved unchanged from `alchemy`, which re-exports them).
- `craft/tool.rs`: `ToolSkill` (a tool and its sub-skill's path), `sub_root`.
- `craft/history.rs`: `WorkHistory`.
- `craft/quality.rs`: `least_quality`, `tool_tenths`.
- `craft/plan.rs`: `StepUse`, `Planned`, `plan`, `outcome`.
- `craft/materials.rs`: `MaterialUse`, `Taken`, `take_material`, `least_material_quality`.
- `craft/work.rs`: `WorkForm`, `new_work_piece`, `dev_work_piece`, `WORK_LABOUR_PERCENT`, `Item::work`, `rolled_from`, `Item::rolls_from`.
- `craft/roll.rs`: `roll_id`. `first_roll(rolls, check)`: the first of these rolls and those after it that `check` allows.
- `craft/draft.rs`: `Draft`, `MOST_DRAFT_NAME`.
- `craft/options.rs`: `Decides`, `OptionTable`.
- `craft/order_size.rs`: `MOST_ORDER_STEPS` (24), `MOST_ORDER_ITEMS` (32), `order_fits`, `named_twice`: how large any item craft's order may be, checked before its tools are looked up; the panels stop adding steps there.
- `craft/finish.rs`: `finish`, `finish_seed`, `FinishRefused`.
- `craft/quench.rs`: `Quench`, `Quenched`, `QUENCH_PERCENT`.
- `craft/heat.rs`: `Heat`, `heat_at`.

## Public API

- Sums: `chance(skill%, steps, extra)` (hundredths of a percent: 100% + skill%, halved once per step past `steps_allowed` = ⌈√skill%⌉ and per `extra`), `succeeds`, `skill_steps(steps, roots)` (steps × mean root ÷ 10, rounded down once), `moved` (Poor to Legendary), `luck_steps` (+1 at 1%, +2 at 0.1%).
- `ToolSkill { tool, skill }` (a craft's list; `ToolSkill::of(list, tool)`), `sub_root(skills, path)`: ∛ of the sub-skill's percent, as `AlchemySkills::sub_root`.
- `WorkHistory { steps, roots: Vec<(ItemKind, u32)>, tool_tenths, bench_roots: Vec<(Craft, u32)> }`: every step so far, each tool's lowest root, the tools' quality in tenths of a step, and the lowest root of a bench's own tool that is no item (the Workbench's Lathe, woodwork plan PR 2; serde default, none in older saves); `add_step(tool, root, quality)`, `add_bench_step(bench, root)` (as Common), `merge`, `root_values` (both kinds).
- `least_quality(materials, chance, history, bench)`: the materials' least quality moved by (steps × mean root ÷ 10 + tool tenths ÷ 10) × 110% at a bench (`crafting_bench::BENCH_PERCENT`), worked in hundredths and rounded down once; only when the chance is `CERTAIN`, though a shortfall from Poor tools always counts. `tool_tenths(quality)`: Common 0, a tenth a step above, Poor −1.
- `plan(materials, before, steps: &[StepUse { tool, root, quality }], skill%, extra, bench) -> Planned { chance, history, quality }`: the chance by this process's steps; the history and quality by every step since the first. `outcome(planned, chance_roll, luck_roll) -> Option<Quality>`.
- `MaterialUse { grams, waste_percent }` (`taken()`: rounded up), `take_material(piece, used, id) -> Option<Taken::{Whole, Cut(Box<Item>)}>` (through `stock::take_grams`; `None` for too little or not stock), `least_material_quality(items)` (a stack by its top, the one used; none as Common).
- `ItemKind::WorkPiece` (Materials, with quality: its least so far) with `ItemForm::Work(Box<WorkForm { becomes, material, grams, materials, history, stage, construction }>)` (`construction`: armour's, which a smith's blank is, smithing plan PR 2; `pattern`: a pattern-welded ingot's, carried into what it becomes, smithing plan PR 7; `jewel`: the jewellery blank it is, jewellery plan PR 2, named "Gold Chain"; none in older saves): "Iron Longsword Blank", "Greenware Stoneware Jug" for fired clay's first stage (`WorkForm::is_greenware`, glass and pottery plan PR 3), the cells of what it becomes, weighing its grams, never stacking. `new_work_piece(form, quality, id, made_at)`, `Item::work()`, `dev_work_piece(material)` (Give Item's: an Iron, or any ingot metal's, longsword blank).
- `Draft { kind, size, request: RollRequest }`: `new(kind, size, request)` (asking only what the kind takes), `fits()` (as one written in must: `RecipeAsk::WriteDraft`), `asked()` (the options its kind takes), `steps(table)` (a step for each distinct tool deciding an asked option, plus finishing), `chance(table, skill%)`, `beyond_skill(table, skill%)` (under 100%: the panel's note). Kept in the recipe book as `recipe::Own::Draft { craft, draft, name, favourite }` (`RecipeBook::write_draft`), names checked by `recipe::fitting_name` (`MOST_DRAFT_NAME`).
- `OptionTable(&[Decides { tool, field, kinds }])` (a craft's, first row covering a kind and option counts; `kinds` empty for all): `tool_for(kind, field)`, `decided_by(kind, tool)`, `kept(kind, asked, used_tools)` (only options whose tool was used; the rest rolled).
- **What a run is rolled from:** `roll_id(parts)`, a stand-in id hashed from the ids and amounts of what goes in. A craft's check keeps it (`rolls`) with what it takes, and the panel, the server's check and the making all use that one, so a run that may begin makes what was shown; the next run, from less of the piece, rolls anew. Never roll a making from a new id. A work piece kept as an item (a smith's blank, Greenware) has an id of its own and keeps its roll in `WorkForm::rolls` (`rolled_from`; its own id in older saves: `Item::rolls_from`). `WorkForm::pot` is Greenware's `pottery::PotShape`. Every craft is tried with many pieces in the server's `combat/craft_roll_tests.rs`. What a draft leaves open is rolled again (up to 16 times) while it would need more, or other, than was put in (`first_roll`: Woodwork, Smithing's shaping, Leatherwork, Tailoring, Jewellery), so a piece is refused only when nothing the draft allows can be made of it.
- `finish(work_piece, draft, quality, wearer, id, made_at, new_id) -> Result<Item, FinishRefused::{NotWorkPiece, OtherKind, Request(Refused)}>`: `item_form::try_make_item` of the draft's kind and size at `quality` (its request already cut down by `OptionTable::kept`), its material the work piece's when the kind takes one, the rest rolled from `finish_seed(work_piece.rolls_from())` (the same however often cancelled); plain: never magical, blessed or cursed.
- `Quench::{Water, Brine, Oil, Potion(Contents)}`: `of(bottle)` (any water but salt, salt water, any oil, a potion), `apply(item)`: a potion's `Quenched { stat, step }` (its strongest dose that can last, an attribute, Health or Mana, not Darkvision) on `Item::quenched`, making it magical; water, brine and oil leave it plain. `Quenched::bonus()`: `QUENCH_PERCENT` (10) of drinking's, Health and Mana as their most, given while worn or held (`bonus::item_bonuses`).
- `Heat::{Cold, Lit}`, `heat_at(bench, now)`: lit only at a fired bench (`crafting_bench::Craft::is_fired`) that is lit (`BenchTools::is_lit`).

## Depends on

- `armour` (`Construction`), `item` (`Item`, `ItemKind`, `Quality`, `Shape`, `MadeAt`), `item_form` (`RollRequest`, `Field`, `fields`, `ItemOrder`, `try_make_item`, `Refused`), `stock` (`take_grams`, `Stock`), `crafting_bench` (`BenchTools`, `BENCH_PERCENT`, `Craft`), `recipe` (`MOST_NAME_CHARS`), `potion` (`Contents`, `Liquid`, `Water`), `brewing` (`square_root`, `ATTRIBUTE_PER_STEP`, `VITAL_PER_STEP`), `herb` (`Stat`, `cube_root`, `skill_value`, `skill_percent`), `bonus`, `vitals`, `material`, `creature`, `id`, `rng`, `serde`.

## Used by

- `pottery` (its rules: sums, quality, history with `add_bench_step` for the wheel and kiln, `finish`, `MaterialUse`, Greenware as work pieces), `jewellery` (its rules: sums, quality, history with `add_bench_step` for the Lap, `OptionTable`, `finish`, `Quench`, `MaterialUse`, work pieces with `jewel`), `smithing` (its rules: sums, quality, history, `OptionTable`, `finish`, `Quench`, `MaterialUse`, work pieces), `woodwork` (its rules: sums, quality, history with `add_bench_step`, `OptionTable`, `finish`, `Quench`, `MaterialUse`, work pieces), `alchemy` (the sums, re-exported unchanged; `skill_steps` through them), `cooking` (through `alchemy`'s names), `recipe` (`Own::Draft`), `item` (`ItemKind::WorkPiece`'s row, `Item::quenched`), `item_form` (`ItemForm::Work`, Give Item), `bonus` (`Quenched::bonus`), `value` (a work piece's material); client `item_art` (work pieces drawn as their material's stock, `stock.rs`). Each craft's children later.

## Notes

- Claude's first guesses for the owner to tune: tools' tenths, `QUENCH_PERCENT`, `WORK_LABOUR_PERCENT`, a draft's steps (a step per deciding tool), the bench's 10% on the skill and tool part only, Poor tools counting even when the chance is short.
- A draft's options not decided by a tool the process used are rolled, not refused; a request the kind can't keep (blades only take iron, copper, silver and gold for now) refuses the finish, naming the option.
- Water, brine and oil leave no bonus; Smithing gives them meaning as the quench's speed (`smithing::quench_steps`, `quench_risk`).
