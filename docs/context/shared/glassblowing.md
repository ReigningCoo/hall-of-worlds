# shared: glassblowing

Glassblowing (glass and pottery plan PR 2, owner 2026-12-01; the plan and its decisions are `docs/context/design/crafting.md`): two processes on `shared::craft`, each a row of steps with one of five tools, each tool with its own sub-skill under `crafting/glassblowing`. Melting gives Glass stock by grams and colour; blowing makes a draft's bottle, vessel or apparatus from it. Both only at a lit Glass Furnace (`crafting_bench::Craft::GlassFurnace`, its lehr its own) or a town's by its Glassworks. Glass's goods (colours, colourants, Sand, Soda, Lime) are `shared::glass`; the order the server runs is PR 4 (`GlassblowingOrder`, `check_glassblowing`; the server's `connections/glass_pottery/`), the panel PR 5.

## Files

- `crates/shared/src/glassblowing.rs`: the module list and re-exports. Tests in `glassblowing/tests.rs` (tools, bench, shop, learning, times), `melt_tests.rs` and `blow_tests.rs`.
- `glassblowing/skills.rs`: the paths, `SUB_SKILLS`.
- `glassblowing/tool.rs`: `Tool`.
- `glassblowing/learn.rs`: `learn_sub_skills`.
- `glassblowing/flux.rs`: `Flux`, `ASH_PER_SAND`, `SODA_PER_SAND`, `LEAD_PER_SAND`.
- `glassblowing/melt.rs`: `Melt`, `MeltRefused`, `MeltChecked`, `GOLD_PER_KG`, `MELT_YIELD_PERCENT`, `CULLET_LOSS_PERCENT`, `NO_LIME_STEPS`, `OFF_COLOUR_STEPS`.
- `glassblowing/melt_plan.rs`: `colour_halvings`, `plan_melt`, `glass_piece`, `melted`.
- `glassblowing/product.rs`: `Product`, `PRODUCTS`, `GLASS_VESSELS`.
- `glassblowing/blowing.rs`: `Blowing`, `GlassStep`, `BlowRefused`.
- `glassblowing/options.rs`: `OPTIONS`, `request_for`.
- `glassblowing/blow_plan.rs`: `plan_blowing`, `blow_history`, `glass_steps`, `rolled`, `UNANNEALED_HALVINGS`, `UNANNEALED_STEPS`, `MOULD_STEPS`, `GREEN_STEPS`.
- `glassblowing/make.rs`: `glass_use`, `blow`, `Blown`, `MOIL_PERCENT`, `LEAST_CULLET_GRAMS`.
- `glassblowing/order.rs`: `GlassblowingOrder`, `GlassJob`.
- `glassblowing/order_check.rs`: `Glassworks`, `GlassOrderRefused`, `MeltParts`, `BlowParts`, `GlassChecked`, `Inventory::glass_tool`, `Inventory::check_glassblowing`. Tests in `order_tests.rs`.
- `glassblowing/run.rs`: `Tool::first_seconds`, `Tool::seconds`, `melt_seconds`, `blow_seconds`, `ticks`, `GLASS_PRACTICE`, `MELT_SECONDS_A_KG`.

## Public API

- `Tool::{GlassPot, BlowingIron, Jacks, Pontil, Lehr}` (serde, new ones at the end; ordered as a blowing's steps go): `ALL`, `name()`, `sub_skill()` (Melting, Blowing, Shaping, Finishing, Annealing), `item()` (`ItemKind::GlassPot`, `BlowingIron`, `Jacks`, `Pontil`; `None` for the Lehr, a Glass Furnace's own), `of_item`, `index`. The Blowing Iron is not called a Blowpipe: that is Jewellery's.
- `GLASSBLOWING`, `MELTING`, `BLOWING`, `SHAPING`, `FINISHING`, `ANNEALING`, `SUB_SKILLS`. `learn_sub_skills(carried, skills)`: a tool's sub-skill on first carrying it (the lehr's Annealing by practice at a furnace: the server practises every step's sub-skill each run).
- Melting: `Melt { sand, flux: Option<&Item>, lime, cullet: &[&Item], colourant: Option<&Item>, furnace }` (Sand and Lime as counts). `check() -> Result<MeltChecked { colour, grams, flux, lime, colourant, steps }, MeltRefused>`: no furnace, nothing to melt, a missing or wrong flux, a flux with no sand, too little flux (`Flux::needed`: per Sand 25 Ash, 1 Soda or 500 g of a Lead ingot), cullet that isn't glass (or of several colours melted alone), a wrong or short colourant (one a kilogram; Manganese under its dose clears green glass), gold not in lead glass. `Flux::{Ash, Soda, Lead}` (`of(item)`, `colour`: green, clear, crystal; `wants_lime`: soda only). The colour is the colourant's (a Gold ingot's `GOLD_PER_KG` strikes Ruby), else the flux's, else the cullet's. Lime as much as the sand; soda glass short of it a step down (`NO_LIME_STEPS`), cullet of another colour a step down (`OFF_COLOUR_STEPS`). Glass given: the batch × `MELT_YIELD_PERCENT` (80) and the cullet less `CULLET_LOSS_PERCENT` (5). `plan_melt(melt, checked, pot quality, skills)`: one step, extra halvings by colour (`colour_halvings`: crystal and opaque white 1, ruby 2), quality from the cullet, lead and gold moved by the steps, the Glass Pot's sub-skill and quality, at a bench. `melted(checked, quality, made_at, new_id)`: pieces of at most 10 kg; `glass_piece(colour, grams, quality, id, made_at)`.
- Products (`PRODUCTS`, `Product::of(draft)`): Bottles, glass vessels (`GLASS_VESSELS`: Cup, Goblet, Wine Bottle, Jug, Flask, or any glass one rolled), and the Retort, Alembic and Pelican. `Product { kind, vessel, pontil }`: goblets, jugs and the apparatus are finished on the Pontil.
- Blowing: `Blowing { draft, steps: [GlassStep { tool, quality }], glass: &Item, mould, furnace }`. `check() -> Result<&Product, BlowRefused>`: refuses what glass doesn't make, an unfit draft, a non-glass material, no furnace, steps out of order (Blowing Iron, Jacks, Pontil, Lehr; each once, never the Glass Pot), a missing tool (`needs`: the Blowing Iron; the Jacks unless blown into a mould; the Pontil for what is finished on it), glass stock of no known colour. `annealed()`, `colour()`.
- Options: `OPTIONS` (`craft::OptionTable`): the Blowing Iron decides a vessel's kind (`Field::Vessel`); nothing else is an option yet (size, shape, rims, handles and feet have no fields). `request_for(draft, used)`: cut down to what was decided, so never filled with a liquid or a potion.
- Chance and quality: `plan_blowing(blowing, skills)`: chance by the steps and Glassblowing, halved once more without the lehr (`UNANNEALED_HALVINGS`); quality from the glass moved by `glass_steps` (green forest glass, no lehr, a mould: a step down each), every step's sub-skill and tool (the lehr through `WorkHistory::add_bench_step(Craft::GlassFurnace)`), always at a bench. `rolled`.
- Making: `glass_use(blowing, work_piece) -> Result<MaterialUse, BlowRefused::TooLittle>`: the item's weight (its usual make from `craft::finish_seed`) with `MOIL_PERCENT` (30) on top. `blow(blowing, used, history, quality, wearer, work_piece, made_at, new_id) -> Result<Blown { item, cullet }, FinishRefused>`: through a work piece and `craft::finish`, made of Glass, empty; the moil back as cullet of the same colour and quality (if `LEAST_CULLET_GRAMS` or more).
- Times: `Tool::first_seconds` (Glass Pot 90, Lehr 60, Blowing Iron 30, Jacks and Pontil 20), `seconds(skills)` (less twice the sub-skill's root), `melt_seconds(grams, skills)` (`MELT_SECONDS_A_KG` a kilogram past the first), `blow_seconds(steps, skills)`, `ticks`; `GLASS_PRACTICE` (8).

- The order (PR 4): `GlassblowingOrder { job, bench, count }`, `GlassJob::Melt { sand, lime, flux, cullet, colourant }` (Sand and Lime counts from any carried stacks, the rest by id) or `GlassJob::Blow { draft, steps: [Tool], glass, mould }`; `named()`. `Glassworks { bench, town, lit }` (`furnace()`: a town's, or a bench faced and lit). `Inventory::glass_tool(tool, works)`: the furnace's best, else carried, else a town's at Common; the lehr only at a furnace (real or a town's). `Inventory::check_glassblowing(order, works, skills) -> Result<GlassChecked, GlassOrderRefused>` (`NoTool`, a melt needing the Glass Pot too; `NotCarried`, named twice or too little Sand or Lime; `Melt`, `Blow`): `GlassChecked::Melt { parts, checked, planned }` or `Blow { parts, used, planned }` (`used` rolled from `parts.rolls`, `craft::roll_id`; any vessel asked for is settled first to one the row can blow from the glass there is, `vessel::any_vessel`), with `planned()`, `tools()` (a melt's the Glass Pot) and `ticks(skills)`; `MeltParts::with_melt`, `BlowParts::with_blowing` lend the rules their borrowed forms.

## Depends on

- `craft` (sums, `Draft`, `OptionTable`, `Planned`, `WorkHistory`, `MaterialUse`, `WorkForm`, `finish`), `glass` (`GlassColour`, `Colourant`, grams), `stock` (`StockForm`, `Stock::Glass`, `new_item`), `crafting_bench` (`Craft::GlassFurnace`), `item`, `item_form`, `vessel` (`VesselKind`), `campfire` (`ASH_GRAMS`), `material`, `herb` (skill values), `skill`, `energy`, `creature`, `id`.

## Used by

- `crafting_bench` (`GLASS_FURNACE_TOOLS` are its tools' kinds), `item` (the tools' rows, `glassblowing_def.rs`), `shop` (Glassworks sell the tools). `ability` (`Ability::Glassblowing`), `protocol` (`ClientMessage::Glassblow`), the server's `connections/glass_pottery/` (PR 4). The client's panel (PR 5) later.

## Notes

- Claude's first guesses for the owner to tune: the flux per Sand, gold per kilogram, the yield and cullet loss, every quality step and halving, which products need the Pontil, a mould dropping the Jacks, the moil, times and the tools' weights.
- A blown item keeps its glass's colour (PR 5: `ware::Finish::Glass`, set by `blow`), which the client draws.
- Nothing waits: melting and annealing are long steps of the run (owner).
