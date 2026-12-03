# shared: leatherwork

Leatherwork's goods (leatherwork plan PR 4, owner 2026-12-01; plan `C:/Users/rycoc/.claude/plans/leatherwork-code.md`): one row of steps, as Woodwork's, at a Leatherworker's Bench (`crafting_bench::Craft::LeatherBench`) or with carried tools, each with one of four tools, each tool with its own sub-skill under `crafting/leatherwork`. On the crafting rules (`shared::craft`): whatever is mainly leather is made from leather stock (`shared::stock`, tanned by `shared::tanning`), sewn with thread or sinew, with Smithing's buckles and rivets (`shared::part`), hardened in hot water on the Last, and finished with oil or a potion. Its parts, straps and leather cords, are for Smithing's plate and Jewellery's necklaces. Drafts are its Templates (`recipe::Craft::Leatherwork`). Rules only: the server is PR 5, the panel PR 6.

## Files

- `crates/shared/src/leatherwork.rs`: the module list and re-exports. Tests in `leatherwork/tests.rs` (tools, bench, laces, products, options, footwear's options) and `making_tests.rs` (making).
- `leatherwork/tool.rs`: `Tool`, the paths.
- `leatherwork/lace.rs`: `Lace`, `LaceForm`, `LACE_LEATHERS`, `STRAP_GRAMS`, `CORD_GRAMS`, `roll_lace`.
- `leatherwork/product.rs`: `Product`, `PRODUCTS`, `CORDS`.
- `leatherwork/options.rs`: `OPTIONS`, `tool_kind`, `LEATHER_VESSEL`, `request_for`, `draft_allowed`.
- `leatherwork/making.rs`: `LeatherStep`, `Making`, `MakeRefused`, `SINEW`, `leather_of`, `thread_grams`.
- `leatherwork/plan.rs`: `chance_steps`, `plan_making`, `rolled`.
- `leatherwork/make.rs`: `LeatherUses`, `part_uses`, `make`, `WASTE_PERCENT`, `THREAD_PER_KG`, `LEAST_THREAD`, `GRAMS_A_RIVET`.

## Public API

- `Tool::{RoundKnife, Awl, Last, Stamps}` (serde; new ones at the end): `ALL`, `name()`, `sub_skill()` (Clicking, Stitching, Moulding, Tooling), `item()` (`ItemKind::{RoundKnife, Awl, Last, Stamps}`, each an item of its own, `item/leather_def.rs`), `of_item(item)`, `index()`. `LEATHERWORK` (`tanning::LEATHERWORK`), `CLICKING`, `STITCHING`, `MOULDING`, `TOOLING`.
- Laces: `ItemKind::{Strap, LeatherCord}` (Materials, 1 × 1, counted with quality, `ItemKind::is_lace`), `ItemForm::Lace(LaceForm { lace: Lace::{Strap, Cord, Thong}, leather })` ("Rawhide Thong"), `STRAP_GRAMS` (30) and `CORD_GRAMS` (8) each, `LACE_LEATHERS` (Leather, Suede, Rawhide, Buff Leather), `roll_lace(rng, kind, leather)` (`give_form_to`'s arm: the leather asked, else rolled; a cord or a thong rolled). Field: Material.
- Products (`PRODUCTS`, `CORDS`, `Product::of(kind, construction)`, `Product::all()`): footwear (Shoes, Boots, Sandals, Slippers), belts (a buckle), pouches, herb pouches, backpacks (two buckles), gloves, fingerless gloves, vests, doublets, trousers, skirts, caps and hats, armour of construction Leather (torso, arms, legs, shoulders, waist, feet, helmets, gorgets: moulded), brigandines (`PlatesInCloth`: hardened leather plates, riveted), quivers, bolt cases, shot pouches, slings, lassos, waterskins (`Vessel`), sheaths, scabbards (moulded) and frogs (a buckle), straps by 4 and cords by 12 (cut, not sewn). `Product { kind, tools, construction, sewn, buckles, riveted, moulded, batch }`: the tools its row must have; armour's construction (none asked is Leather); sewn takes thread or sinew at the Awl; buckles exactly; rivets by weight; moulded may be hardened.
- Options (`OPTIONS`, `craft::OptionTable`; owner: options belong to tool steps): the Round Knife decides an armour's style, which vessel, footwear's height and toe; the Awl an armour's construction, footwear's build and fastening; the Last footwear's heel (and the fit: the draft's size, always kept); the Stamps footwear's decoration, any dye and finish. A product's leather is always its stock's. `request_for(draft, product, used)`: kept options, armour's construction the product's, a vessel a waterskin (`LEATHER_VESSEL`); `draft_allowed` refuses other vessels.
- Making: `Making { draft, steps: [LeatherStep { tool, quality }], leather: [&Item], thread: Option<&Item>, metal: [&Item], water, finish: Option<craft::Quench>, bench }`. `check() -> Result<&Product, MakeRefused>`: refuses kinds not made (`NotMade`), unfit drafts or other vessels (`DraftUnfit`), a tool missing from the row, no leather, other stock (`NotLeather(at)`), leathers mixed, thread missing where sewn or given where cut (thread stock or a sinew, `thread_grams`), buckles not exactly the product's or other metal (`Buckles`), rivets missing or where none go, hot water with no Last, on what isn't moulded or on leather other than Leather (`Hardening`), a finish of water or brine or with no Stamps (`Finish`). `material()`, `hardened()` (`water`), `finished_material()` (Hardened Leather when hardened), `rivets()` (counted), `leather_of(item)`.
- `plan_making(making, skills) -> craft::Planned`: the chance by `chance_steps` (the row's, a finish one more) and the Leatherwork skill; quality from the leather's, thread's and metal's least, each step's sub-skill root and tool quality, 10% more at a bench. `rolled` is `craft::outcome`.
- `part_uses(making, product, work_piece) -> Result<LeatherUses { leather, thread, rivets }, MakeRefused>`: the product's weight (its usual make from `craft::finish_seed`, a batch's) in leather shared among the pieces, `WASTE_PERCENT` (30) on top (`TooLittle(at)`); thread `THREAD_PER_KG` (10 g a kg) at least `LEAST_THREAD` (2 g); a brigandine's rivets a `GRAMS_A_RIVET` (50 g); `WrongLeather` when the finishing rules can't make it of that leather. `make(...) -> Result<Item, craft::FinishRefused>`: a work piece of the finished material finished by `craft::finish`, counted by its batch, the finish applied (`Quench::apply`).
- Footwear's own options (`footwear::FootwearAsk`, `roll_to`; `RollRequest::{build, height, toe, heel, fastening, decoration}` with their `Field`s and `Choices` lists) are this PR's too: see `footwear.md`.

## Depends on

- `craft` (sums, `Draft`, `OptionTable`, `Planned`, `WorkHistory`, `MaterialUse`, `WorkForm`, `finish`, `Quench`), `item`, `item_form` (`RollRequest`, `Field`, `fields`, `try_make_item`), `stock` (`Stock`, `StockForm`), `butchery` (`Piece` for sinew), `armour` (`Construction`), `vessel` (`VesselKind`), `tanning` (`LEATHERWORK`), `material`, `creature`, `herb` (skill values), `skill`, `id`, `rng`, `serde`.

## Used by

- `item` (`leather_def.rs`: the tools' and laces' rows), `item_form` (`ItemForm::Lace`, `give_form_to`, `fields`), `value` (a lace's leather), `crafting_bench` (`Craft::LeatherBench`'s tools), `shop` (leatherworkers sell the tools, cords and straps). The server (PR 5) and the panel (PR 6) later.

## Notes

- Claude's first guesses for the owner to tune: the products and their tools, buckles and batches; waste, thread and rivets by weight; the laces' weights; which options each tool decides (the Last decides only footwear's heel; fit is the draft's size).
- Brigandines' plates here are hardened leather: metal plates would need a smith's plate part, which doesn't exist yet. Smithing's Fit still cuts plate's straps from leather stock (`smithing::strap_use`); taking Strap parts instead is left for the server PR (PR 5), which touches Smithing's order, server and panel too.
- Hoods and bolas aren't made: no hood takes leather, and bolas aren't of it.
- Tools and laces have no pictures of their own yet (PR 6, models).
