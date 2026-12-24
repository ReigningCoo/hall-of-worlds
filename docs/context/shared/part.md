# shared: part

Smithing's part items (smithing plan PR 5, owner 2026-12-01; plan in `docs/context/design/crafting.md`): metal pieces a smith makes for other crafts to join, each keeping its metal, quality and any quench bonus (`Item::quality`, `Item::quenched`) for what it is joined to. Buckles and rivets for Leatherwork's goods; weapon heads, arrowheads, bolt heads, cask hoops, steel crossbow prods and fittings for Woodwork's Joinery (woodwork plan PR 10). A weapon head and a prod carry the whole weapon they become, shaped at the anvil, so hafting only adds the wood. Not how they are made (that is `smithing`: parts are worked from its head and bar blanks), nor the joining (each joining craft's own PR).

## Files

- `crates/shared/src/part.rs`: the module list and re-exports. Tests in `part/tests.rs`; making them at the forge is tested in `smithing/parts_tests.rs`.
- `part/design.rs`: `BuckleShape`, `Fitting`, `HeadOf`, `PartDesign`, `designs`.
- `part/fitted.rs`: `Fitted`.
- `part/form.rs`: `PartForm`.
- `part/grams.rs`: the simple parts' weights (iron's, by the metal's density) and cells.
- `part/roll.rs`: `PART_KINDS`, `batch`, `metals`, `dev_metal`, `part_to`.
- `part/choices.rs`: `part_choices`.

## Public API

- Kinds (`item/part_def.rs`, Materials, with quality): `ItemKind::{Buckle, Rivets, WeaponHead, Arrowheads, BoltHeads, CaskHoops, CrossbowProd, Fittings}`, `ItemKind::is_part`, `PART_KINDS`. Rivets, arrowheads and bolt heads are counted, stacking by form and quality (as ammunition); `batch(kind)` is how many one smithing run makes (rivets 20, arrowheads and bolt heads 12, the rest 1).
- `ItemForm::Part(PartForm)`: `Buckle { shape, metal }`, `Rivets { metal }`, `Head(Box<Fitted>)`, `Arrowheads { head, metal }`, `BoltHeads { head, metal }` (`ranged::Head`), `CaskHoops { size, metal }` (`cask::CaskSize`), `Prod(Box<Fitted>)`, `Fittings { fitting, metal }`. `metal()`, `fitted()`, `design()`, `name()` ("Brass D-ring Buckle", "Iron Bearded Axe Head", "Iron Barrel Hoops"), `grams()` (one piece's), `shape()`.
- `Fitted { becomes, size, weapon: ItemForm }`: the weapon a head or prod becomes (a blade's, blunt weapon's or crossbow's form, rolled whole as Give Item would). `metal()`, `grams()` (the weapon less its haft or stock: `BladeForm::handle_grams`, `BluntForm::haft_grams`, `RangedForm::prod_grams`, at its size), `weapon_name()`, `with_wood(wood)` (the weapon's form with its handle, haft or crossbow stock of `wood`: for Woodwork's hafting).
- Designs (`RollRequest::part`, `Field::Part`): `PartDesign::{Buckle(BuckleShape), Head(ranged::Head), Weapon(HeadOf), Fitting(Fitting)}` (`name()`); `BuckleShape::{Frame, DRing, Double, Roller, Plate}`; `Fitting::{Ferrule, ButtSpike, Langets, CrossbowLock, Hinges, CornerPlates, ShieldBoss, ShieldRim}` (a shield's boss and rim for Woodwork's bare wooden shields, the rim bent to the shield at Joinery); `HeadOf::{Axe, Spear, Polearm, Mace, Hammer}` (`kind()`, `of(kind)`); `designs(kind)` (arrowheads Bodkin, Broadhead, Barbed, Trilobate, Blunt; bolt heads Bodkin, Broadhead, Blunt; none for rivets, hoops and prods).
- `fields`: Buckle, Arrowheads, BoltHeads and Fittings take Part and Material; WeaponHead Part, Material and Limits (the weapon's); CaskHoops CaskSize and Material; Rivets and CrossbowProd Material.
- `part_to(rng, kind, (size, quality, seed), request, new_id)` (`give_form_to`'s arm): the design asked (refused, `Field::Part`, if the kind doesn't come in it) or rolled; any metal (refused, `Field::Material`, if not a metal), `dev_metal` when none is asked; a head's or prod's weapon given its form by `give_form_to` with the metal and limits asked (a metal it takes when none is asked; limits making it another family's kind refused, `Field::Limits`).
- `metals()` (every metal), `part_choices(kind, quality, request)` (`item_form::choices`' arm: designs, metals (a head's or prod's those its weapon takes), cask sizes for hoops).

## Depends on

- `item` (`ItemKind`, `Item`, `Quality`, `Shape`), `item_form` (`ItemForm`, `RollRequest`, `Field`, `Refused`, `Choices`, `choices`, `give_form_to`), `ranged` (`Head`, crossbows), `blade` and `blunt` (their forms' weights), `cask` (`CaskSize`), `material`, `creature` (`Size`), `id`, `rng`, `serde`.

## Used by

- `item` (the kinds' rows, category, stacking), `item_form` (`ItemForm::Part`, `give_form_to`, `choices`, `fields`), `value` (the part's metal), `smithing` (`Blank::of` parts, `batch` in `product_grams` and `completed`), `shop` (blacksmiths sell buckles, rivets, arrowheads, hoops and fittings); client `item_art` (`part.rs`, `PartLook`), `craft_panel` (`OptionValue::Part`). Leatherwork's goods join them; `woodwork` (PR 10: `Fit`, `check_metal`, `fit_metal`, hafting by `Fitted::with_wood`) and the server's `connections/woodwork/make.rs` join and take them.

## Notes

- Weights and designs are Claude's first guesses for the owner to tune: buckles 15 to 45 g, a rivet 4 g, arrowheads 8 to 20 g (bolt heads half as much again), a cask's hoops 400 g + 40 g a litre, fittings 60 to 700 g (a shield boss 450 g, a rim 700 g), all iron's scaled by the metal's density.
- A head's weapon is rolled with a placeholder wood until hafted; its weight here leaves the haft out.
- No strap width on buckles yet: any buckle fits any strap.
