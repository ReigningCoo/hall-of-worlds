# shared: pottery

Pottery (glass and pottery plan PR 3, owner 2026-12-01; the plan and its decisions are `docs/context/design/crafting.md`): two processes on `shared::craft`, each a row of steps with one of five tools, each tool with its own sub-skill under `crafting/pottery`. Forming makes a Greenware work piece from clay stock at a Potter's Wheel; firing turns it into a draft's pot at a lit Kiln, perhaps glazed. Pottery's goods (bodies, Grog, glazes) are `shared::clay`; the order the server runs is PR 4 (`PotteryOrder`, `check_pottery`; the server's `connections/glass_pottery/`), the panel PR 5.

## Files

- `crates/shared/src/pottery.rs`: the module list and re-exports. Tests in `pottery/tests.rs` (tools, benches, shop, learning, times), `form_tests.rs` and `fire_tests.rs`.
- `pottery/skills.rs`: the paths, `SUB_SKILLS`.
- `pottery/tool.rs`: `Tool`.
- `pottery/learn.rs`: `learn_sub_skills`.
- `pottery/product.rs`: `Product`, `PRODUCTS`, `CLAY_VESSELS`.
- `pottery/forming.rs`: `Forming`, `PotStep`, `Temper`, `FormRefused`.
- `pottery/form_plan.rs`: `form_steps`, `form_history`, `form_materials`, `plan_forming`, `rolled`, the forming's quality steps and `UNWEDGED_HALVINGS`.
- `pottery/form_make.rs`: `clay_use`, `ClayUse`, `form`, `CLAY_WASTE_PERCENT`, `CLAY_PER_TEMPER`, `WorkForm::is_greenware`.
- `pottery/glazing.rs`: `Glazing`, `GLAZE_PER_KG`, `SALT_PER_KG`.
- `pottery/firing.rs`: `Firing`, `FireRefused`.
- `pottery/fire_plan.rs`: `fire_steps`, `fire_history`, `plan_firing`, `UNGLAZED_STEPS`.
- `pottery/fire_make.rs`: `fire_use`, `GlazeUse`, `fire`.
- `pottery/order.rs`: `PotteryOrder`, `PotJob`.
- `pottery/shape.rs`: `PotShape { vessel, size }`, what Greenware was thrown as (`WorkForm::pot`); `fired_as` a draft, refused for another vessel or size, any vessel firing as the one thrown. Older saves' Greenware has none and fires as any.
- `pottery/order_check.rs`: `Potshop`, `PotOrderRefused`, `PotParts`, `PotChecked`, `Inventory::pot_tool`, `Inventory::check_pottery`. Tests in `order_tests.rs`.
- `pottery/options.rs`: `OPTIONS`, `WHEEL_DECIDES`, `request_for`.
- `pottery/weight.rs`: `finishing_draft`, `fired_grams`.
- `pottery/run.rs`: `Tool::first_seconds`, `Tool::seconds`, `form_seconds`, `fire_seconds`, `ticks`, `POTTERY_PRACTICE`, `DRYING_SECONDS`.

## Public API

- `Tool::{WedgingWire, Wheel, TurningTool, GlazeMop, Kiln}` (serde, new ones at the end; ordered as a forming's steps go): `ALL`, `name()`, `sub_skill()` (Wedging, Throwing, Turning, Glazing, Firing), `item()` (`ItemKind::WedgingWire`, `TurningTool`, `GlazeMop`; `None` for the wheel and kiln), `bench()` (`Craft::PottersWheel`, `Craft::Kiln` for those two), `forms()` (wedging, throwing, turning), `of_item`, `index`.
- `POTTERY`, `WEDGING`, `THROWING`, `TURNING`, `GLAZING`, `FIRING`, `SUB_SKILLS`. `learn_sub_skills(carried, skills)`: a carried tool's sub-skill on first carrying it (Throwing and Firing by practice at their benches: the server practises every step's sub-skill each run).
- Products (`PRODUCTS`, `Product::of(draft)`): clay vessels (`CLAY_VESSELS`: Cup, Jug, Tankard, Flask, or any clay one rolled), the Bowl, the Mortar and Pestle, and the refractory Cupel and smith's Crucible. `Product { kind, vessel, turned, refractory }`: jugs, tankards and bowls need the Turning Tool; refractory wares take Grog only and are never glazed. `holds_liquid()`: vessels.
- Forming: `Forming { draft, steps: [PotStep { tool, quality }], clay: &Item, sand, grog, wheel }` (Sand and Grog as counts). `check() -> Result<&Product, FormRefused>`: refuses what clay doesn't make, an unfit draft, a non-ceramic material, no wheel, steps out of order (Wedging Wire, wheel, Turning Tool; each once, no firing's), a missing tool (`needs`: the wheel; the Turning Tool for what is turned), clay that isn't clay stock or not the body asked for, two tempers, temper not wedged in (or Sand in a refractory ware), a refractory ware without Grog. `body()`, `temper()`, `wedged()`.
- Forming's plan: `form_steps` (porcelain +1, tempered porcelain back to 0, untempered earthenware or stoneware −1, unwedged −1), `form_materials` (the clay's quality moved by them: what the Greenware keeps as `WorkForm::materials`), `form_history` (the wheel through `add_bench_step(Craft::PottersWheel)`), `plan_forming(forming, skills)`: chance by the steps and Pottery, halved once more unwedged (`UNWEDGED_HALVINGS`), always at a bench. `rolled`.
- Making Greenware: `clay_use(forming, work_piece) -> Result<ClayUse { clay: MaterialUse, temper }, FormRefused>`: the fired pot's weight (`fired_grams`) with `CLAY_WASTE_PERCENT` (25: water and trimmings) on top, and a temper item a `CLAY_PER_TEMPER` (4 kg) of clay; `TooLittle`, `TooLittleTemper`. `form(forming, used, history, quality, work_piece, made_at)`: a work piece of the clay's body at stage 1, "Greenware Stoneware Jug" (`WorkForm::is_greenware`: ceramic, stage 1).
- Glazes: `Glazing::{Lead { green }, Tin, Ash, Salt, Celadon}`: `of(glaze, colourant)` (a Glaze pot, Ash or Salt; a Copper Oxide turns lead green, any other colourant, or copper on another glaze, is no glazing), `name`, `suits(body)` (celadon and salt only on stoneware or porcelain), `mopped()` (all but salt, thrown into the kiln), `steps()` (ash −1, celadon +1), `needed(grams)` (`GLAZE_PER_KG` 250 g of glaze or ash, `SALT_PER_KG` 50 g of salt, a kilogram of ware; at least one item), `colourant()`.
- Firing: `Firing { draft, steps, greenware, glaze, colourant, kiln }`. `Firing::route(glazing)`: unglazed the Kiln; glazed the Kiln, Glaze Mop, Kiln; salt the Kiln twice. `check() -> Result<&Product, FireRefused>`: refuses what clay doesn't make, an unfit draft, what isn't Greenware or was formed as another kind, no kiln, a route not the glaze's (`Order`, or `MissingTool` when short), a mop or second firing with nothing to glaze, a wrong glaze or colourant, an unsuited body, a glazed refractory ware. `work()`, `body()`, `glazing()`.
- Firing's plan: `fire_steps` (the glaze's, or −1 for an unglazed vessel, `UNGLAZED_STEPS`), `fire_history` (the Greenware's history, then the mop and the kiln's `add_bench_step(Craft::Kiln)`), `plan_firing(firing, skills)`: chance by this firing's steps, quality from the Greenware's materials moved by `fire_steps` and every step since wedging, at a bench.
- Making the pot: `fire_use(firing) -> Result<GlazeUse { glaze, colourant }, FireRefused::TooLittleGlaze>`; `fire(firing, quality, wearer, made_at, new_id) -> Result<Item, FinishRefused>`: `craft::finish` of the Greenware (its id's seed, so the weight `clay_use` reckoned with), of its body, empty.
- Options: `OPTIONS` is empty: the wheel decides a vessel's kind (`WHEEL_DECIDES`) and the size, but it is no item, so `request_for(draft, body)` keeps them itself (every forming throws), with the material the body. `finishing_draft`, `fired_grams(draft, body, work_piece)`.
- Times: `Tool::first_seconds` (Kiln 90, wheel 30, the rest 20), `seconds(skills)` (less twice the sub-skill's root), `form_seconds(steps, skills)`, `fire_seconds(steps, skills)` (with `DRYING_SECONDS`, 60, for the first firing's drying), `ticks`; `POTTERY_PRACTICE` (8).

- The order (PR 4): `PotteryOrder { draft, steps: [Tool], job, bench, count }`, `PotJob::Form { clay, sand, grog }` (Sand and Grog counts from any carried stacks: more than is carried is as much as there is, and each run takes what it needs) or `PotJob::Fire { greenware, glaze, colourant }`; `named()`. `Potshop { bench, wheel, kiln, lit, town }`. `Inventory::pot_tool(tool, shop)`: the wheel only at a Potter's Wheel, the kiln's firing only at a Kiln (lit or not: an unlit one refuses as `Fire(NoKiln)`), carried tools the wheel's best, else carried, else a town's at Common. `Inventory::check_pottery(order, shop, skills) -> Result<PotChecked, PotOrderRefused>` (`NoTool`, `NotCarried`, `Form`, `Fire`): `PotChecked::Form { parts, used: ClayUse, planned }` or `Fire { parts, used: GlazeUse, planned }`, with `parts()`, `planned()` and `ticks(skills)`; `PotParts::with_forming`, `with_firing`.

## Depends on

- `craft` (sums, `Draft`, `OptionTable`, `Planned`, `WorkHistory`, `MaterialUse`, `WorkForm`, `finish`, `finish_seed`), `clay` (`Glaze`), `glass` (`Colourant`), `alchemy` (`SALT_GRAMS`), `campfire` (`ASH_GRAMS`), `stock` (`Stock::Clay`), `crafting_bench` (`Craft::PottersWheel`, `Craft::Kiln`), `item`, `item_form`, `vessel` (`VesselKind`), `material`, `herb` (skill values), `skill`, `energy`, `creature`, `id`.

## Used by

- `crafting_bench` (`POTTERS_WHEEL_TOOLS` are its tools' kinds), `item` (the tools' rows, `pottery_def.rs`), `shop` (potters sell the tools), `craft` (`WorkForm::name` for Greenware). `ability` (`Ability::Pottery`), `protocol` (`ClientMessage::Pottery`), the server's `connections/glass_pottery/` (PR 4). The client's panel (PR 5) later.

## Notes

- Claude's first guesses for the owner to tune: every quality step and halving, which products are turned, the waste, temper and glaze amounts, the times and the tools' weights.
- A fired pot keeps its glaze (PR 5: `ware::Finish::Glaze`, set by `fire`; `Glazing` is serde), which the client draws.
- Nothing waits: drying is part of the first firing (owner). The Turning Tool's foot, handle, slip or sgraffito and the glaze have no request fields, so they decide no options.
