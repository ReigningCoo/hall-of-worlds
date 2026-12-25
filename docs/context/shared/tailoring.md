# shared: tailoring

Tailoring's rules (tailoring plan PR 3, owner 2026-12-01; plan `docs/context/design/crafting.md`): six tools, each an item with its own sub-skill under `crafting/tailoring`, on the crafting rules (`shared::craft`). A **process** works stock along a row of steps with no design: raw fibre (`shared::fibre`) carded or combed, spun and plied into thread, woven into narrow cloth on the Band Loom, dyed in a heated Vat with Dye (`shared::dye`), fulled or felted with water; what it did is kept on the stock (`stock::StockForm::textile`). A **making** cuts a design out of cloth with the Shears and sews it with the Needle and thread, perhaps dyeing it in a Vat after or bathing it in a potion as the last step. Benches (Spinning Wheel, Loom, Tailor's Table) are PR 4's (`crafting_bench`); the order the server runs (`TailoringOrder`, `check_tailoring`) PR 5's; the panel PR 6's, tool models PR 8's.

## Files

- `crates/shared/src/tailoring.rs`: the module list and re-exports. Tests in `tailoring/tests.rs` (tools, processes), `making_tests.rs` (making) and `order_tests.rs` (the order).
- `tailoring/tool.rs`: `Tool`, the paths.
- `tailoring/textile.rs`: `Textile`, `Prep`, `Grade`.
- `tailoring/stage.rs`: `Stage`, `fibre_of`, `textile_of`.
- `tailoring/cloth_ask.rs`: `ClothAsk`.
- `tailoring/dye_bath.rs`: `dye_in`, `bath`, `ml_for`, `BOTTLE_ML`, `GRAMS_A_ML`.
- `tailoring/dye_needed.rs`: `bottles_for`, `Inventory::check_tailoring` (checks the row with every bottle of Dye named, then with only those its bath needs, so no order empties more; a stack an earlier run emptied is passed over, `NotCarried` once none is left).
- `tailoring/process.rs`: `Process`, `TailorStep`, `ProcessRefused`, `Processed`.
- `tailoring/process_steps.rs`: each step's rule and waste, `spun_grade`.
- `tailoring/product.rs`: `Product`, `OTHERS`, `padding_layers`.
- `tailoring/options.rs`: `OPTIONS`, `request_for`.
- `tailoring/making.rs`: `Making`, `MakeRefused`, `MOST_CLOTH` (4 pieces, `TooManyPieces`), `cloth_of`.
- `tailoring/make.rs`: `TailorUses`, `uses`, `offcuts`, `make`, `OFFCUT_PERCENT`, `THREAD_PER_KG`, `LEAST_THREAD`.
- `tailoring/dress.rs`: `dress`.
- `tailoring/trim.rs` (PR 3b-2): `fur_grams`, `gold_grams`, `is_fur`, `is_gold`, `GOLD_THREAD_GRAMS`, `GOLD_NET_GRAMS`.
- `tailoring/plan.rs`: `plan_process`, `plan_making`, `hard_steps`, `rolled`.
- `tailoring/run.rs`: times, `TAILOR_PRACTICE`, `learn_sub_skills`.
- `tailoring/order.rs` (PR 5): `TailoringOrder`, `TailorJob`.
- `tailoring/shop.rs` (PR 5): `Tailorshop`, `Inventory::tailor_tool`.
- `tailoring/check.rs` (PR 5): `Inventory::check_tailoring`, `TailorChecked`, `ProcessChecked`, `MakeChecked`, `TailorRefused`.

## Public API

- `Tool::{Cards, Spindle, BandLoom, Vat, Shears, Needle}` (serde; new ones at the end): `ALL`, `name()`, `sub_skill()` (Carding, Spinning, Weaving, Dyeing, Cutting Out, Sewing), `item()` (`ItemKind::{Cards, Spindle, BandLoom, Vat, Shears, Needle}`, `item/tailor_def.rs`, `ItemKind::is_tailor_tool`), `of_item`, `index`, `ease(fibre)` (Cards and Spindle by `Fibre::spins`, Band Loom `weaves`, Vat `dyes`). `TAILORING` (the old leaf's path, practice kept), `CARDING`, `SPINNING`, `WEAVING`, `DYEING`, `CUTTING_OUT`, `SEWING`.
- `Textile { prep, grade, plied, colour, contrast, pattern, cloth, narrow, fulled }` on `StockForm::textile` (none for shop stock and older saves: undyed, wide, Medium singles): `Prep::{Carded, Combed, Tow}`, `Grade::{Coarse, Medium, Fine}`, `words()` (the name's words: "Crimson Striped Wool Twill Band", "Fine Plied Linen Thread", "Combed Flax", "Tow of Flax"). Narrow cloth is named "Band".
- `Stage::{Fibre { prep }, Thread { plied }, Cloth}` (`of`, `of_item`); `fibre_of(form)` (raw fibre's, a source key kept on thread and cloth spun here, else the first spinning into its material).
- Processes: `Process { steps: [TailorStep { tool, quality }], inputs, combed, cloth: ClothAsk, dyes, water, heat, bench, loom, wheel }` (`loom`: at a Loom bench; `wheel`: at a Spinning Wheel), `check(skills) -> Result<Processed { form, tow, dye_ml, unfixed }, ProcessRefused>`. Inputs alike but for grams (a loom's thread may differ in colour). Steps in order: Cards on raw fibre or tow (combing leaves `TOW_PERCENT` 25% as tow; tow carded stays tow, combing it refused); Spindle on readied fibre spins singles graded by `spun_grade` (Spinning's root, the fibre's `spins`, combed +1, a Spinning Wheel +1; tow always Coarse), a second plies, a third refused; Band Loom on thread weaves cloth (`ClothAsk { weave, pattern, cloth }`: plain or twill, velvet, brocade and damask only on PR 4's Loom (`loom`) of silk (velvet wool too); striped, checked or tartan (wool twill) need exactly two thread colours, two colours need one; lawn fine linen plain, net plain), narrow unless `loom`; the Vat (once, heated) dyes anything with Dye bottles (`bath` blends them by the ml, `ml_for`: a ml per 2 g) or with water felts loose fibre that felts (Felt cloth) or fulls cloth that fulls, once. Shears and Needle need a design. Waste: carding 5%, spinning 5%, plying 2%, weaving 10%, felting 10%, fulling 5%.
- Makings: `Making { draft, steps, cloth, thread, dyes, potion, heat, bench }`, `check() -> Result<Product, MakeRefused>`: the Shears and Needle must be in the row, the Vat may be (dye or a potion, not both, heated; a potion bath only as the last step); cloth alike, narrow bands only for belts and neckwear; thread stock. `Product::of(kind, construction)`: every clothing and underclothes kind (leather ones are Leatherwork's, told apart by the cloth), surcoats, tabards, cloaks, and Padded armour (padded gloves and chausses, arming caps and vests, torso, arm and leg padding), quilted in `padding_layers` (18 + 3 × Sewing's root, at most 30).
- `uses(making, product, work_piece, skills) -> Result<TailorUses { cloth, offcuts, thread, dye_ml, layers }, MakeRefused>`: the usual make's weight in cloth shared among the pieces with `OFFCUT_PERCENT` (15%) on top, given back by `offcuts(...)` as a smaller piece of the same cloth, at the least quality of the pieces cut; thread `THREAD_PER_KG` (20 g a kg) at least `LEAST_THREAD` (2 g); `fur` and `gold` grams, refused (`MakeRefused::{Fur, Gold}`) when missing, short, the wrong stock or given where none is needed; `WrongCloth` when the garment can't be of that cloth. `make(...)`: a work piece of the cloth finished by `craft::finish`, then `dress`ed (the cloth's weave and pattern on clothes, lawn or net on underclothes, its colours or the Vat's dye as `armour::Dye::Blend`; `ClothingForm::takes_cloth`, `UnderForm::takes_cloth`), then the potion applied (`Quench::apply`).
- Options (`OPTIONS`): the Shears decide style, construction and a garment's cut (`Field::Tailored`, PR 3b), the Vat dye, the Needle finish and what is stitched on (`Field::Sewn`); material is always the cloth's; `request_for` asks undyed (the colour put on by `dress`).
- `plan_process`, `plan_making`: chance by the row's steps and Tailoring, one halving more for each step the fibre takes hard (`Ease::Hard`) while its sub-skill's root is under `HARD_UNTIL_ROOT` (2) (`hard_steps`); quality from the inputs' least, steps and tools, 10% at a bench, a step poorer for an unfixed dye. `rolled` is `craft::outcome`.
- `Tool::first_seconds` (Cards and Shears 10, Spindle and Vat 30, Needle 40, Band Loom 60), `seconds(skills)` a tenth less per point of the sub-skill's root (at most half), `seconds_at(skills, wheel)` (a Spindle's step at a Spinning Wheel `WHEEL_SPEED`, 3, times as fast), `run_seconds(steps, skills, wheel)`, `run_ticks(steps, skills, wheel)`, `TAILOR_PRACTICE` (8 a step), `learn_sub_skills` (a tool carried teaches its sub-skill).

- The order (PR 5): `TailoringOrder { steps, job, bench, count }` (`ClientMessage::Tailor`), `TailorJob::Process { inputs, combed, cloth, dyes, water }` or `Make { draft, cloth, thread, fur, gold, dyes, potion }` (fur and gold since PR 3b-2, grams taken off), all carried: inputs used up whole, cloth cut by `uses`, dyes as `(stack, count)` (every bottle emptied), water and a potion single bottles (given back empty); `named()`. `Tailorshop { bench, craft, town, heat }`: `tailor_tool(tool, shop)` the bench's best, else the best carried, else a town's at Common; `at_bench()` a real or town bench (10% better), `loom()` at a Loom or in town, `wheel()` at a Spinning Wheel or in town. `check_tailoring(order, shop, skills)`: nothing named twice or missing (`NotCarried`), each tool to hand (`NoTool`), the water fresh water (`Water`), the potion a potion (`Potion`), then `Process::check` with `plan_process` (`ProcessChecked { processed, planned, dye_stacks, .. }`) or `Making::check`, `uses` (rolled from `craft::roll_id`) and `plan_making` (`MakeChecked { product, uses, planned, .. }`, `with_making`); `TailorChecked::steps()` for `run_ticks`.

## Depends on

- `craft` (sums, `Draft`, `OptionTable`, `Planned`, `WorkHistory`, `MaterialUse`, `WorkForm`, `finish`, `Quench`), `stock`, `fibre` (`Fibre`, `Ease`), `dye` (`Tint`, `colour_name`), `potion` (`Liquid::Dye`), `clothing` (`Weave`, `Pattern`, `ClothingForm::takes_cloth`), `underclothes` (`Cloth`, `UnderForm::takes_cloth`), `armour` (`Construction`, `Dye`), `item`, `item_form`, `herb` (`Rgb`, skill values), `skill`, `energy`, `material`, `creature`, `id`, `rng`, `serde`.

## Used by

- `stock` (`StockForm::textile`, names), `item` (`tailor_def.rs`), `shop` (tailors sell the tools), `crafting_bench` (its benches hold the tools, PR 4; `Craft` for `Tailorshop`), `ability` (`Ability::Tailor`, PR 5), `protocol` (the order, `Tailored`), the server (`connections/tailor.rs`, PR 5), the client's `tailoring` panel (PR 6).

## Notes

- Claude's first guesses for the owner to tune: every waste, the dye per gram, the grade sums, the times, padding's layers, which products may be of narrow bands, tools' weights and cells.
- A garment's own options are asked of a design since PR 3b (`clothing::GarmentAsk`, Shears' and Needle's; padded torsos' sleeves the Shears'); a fur lining takes Fur leather by `fur_grams` (`Making::fur`) and gold thread a Gold Ingot's grams (`gold_grams`: `GOLD_THREAD_GRAMS` 5 on underclothes, `GOLD_NET_GRAMS` 30 a headdress's gold net; `Making::gold`) until Jewellery draws gold thread; the Designs tab's pickers and the panel's fur and gold boxes are `client: tailoring`'s and `craft_panel`'s (3b-3). Garments wholly of fur (caps, tippets) aren't made yet: fur isn't cloth.
- Padded armour keeps its rolled cover colour; only clothes and underclothes take the cloth's colours.
- The Vat's heat is the workshop's (`Tailorshop::heat`): the server finds a lit fire faced, a lit campfire within 2 cells of a bench, or a town's.
- Claude's choices in PR 5 for the owner to check: every input carried (nothing from the Tailor's Table's storage or lying in reach yet); dye named by stack and count, every bottle named emptied whatever is left; a failure uses everything up; a town's workshop has the Loom and Spinning Wheel too; Tailor given to everyone for now, as the other crafts.
- Tools' models are `client: item_art`'s `tool/tailoring.rs` (PR 8); the players' page is `docs/tailoring.md`.
