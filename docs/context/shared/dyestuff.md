# shared: dyestuff

Dyestuffs (tailoring plan PR 1): the bought ones as items (`ItemKind::Dyestuff`: kermes, indigo, orchil, murex purple, oak galls, safflower, cochineal), Alum Stone (`ItemKind::AlumStone`), and what every dye source gives (`Dyeing`: a colour and a mordant), bought or a plant (woad, weld, madder, saffron crocus, turmeric, henna herbs; walnut, elder fruit; onion). Made into Dye (`shared::dye`) and Alum Stone into Alum in the Alchemy panel (PR 2: `shared::alchemy`'s Grind and `Solid::AlumStone`). Plan: `docs/context/design/crafting.md`; research: `research-tailoring.md`.

## Files

- `crates/shared/src/dyestuff.rs`: the module list, re-exports, `ALUM_STONE_GRAMS` (200). Tests in `dyestuff/tests.rs`.
- `dyestuff/kind.rs`: `Dyestuff` and its table.
- `dyestuff/dyeing.rs`: `Mordant`, `Dyeing`, `Plant`, `PlantDye`, `PLANT_DYES`.
- `dyestuff/form.rs`: `DyestuffForm`, `new_item`, `Item::dyestuff`.
- `dyestuff/dev.rs`: `dev_dyestuff`.

## Public API

- `Dyestuff` (`ALL`, `key`, `of_key`, `name`, `grams` an item (murex 1 g, the rest 50 or 100), `dyeing`, `per_kg` (fine units), `often` (shops' weight), `every_dyeing`).
- `Mordant::{None, Alum, Iron}`; `Dyeing { colour: herb::Rgb, mordant }`: `of_plant(plant, key)`, `of(item)` (a dyestuff item, or a herb, fruit or vegetable in `PLANT_DYES`).
- `Plant::{Herb, Fruit, Vegetable}`, `PlantDye { plant, key, dyeing }`, `PLANT_DYES` (9).
- `DyestuffForm { dyestuff }` (`ItemForm::Dyestuff`): name, one cell, grams; items of one dyestuff stack, counted, no quality. `new_item(dyestuff, count, id, made_at)`, `Item::dyestuff()`.
- `dev_dyestuff(seed)`: Give Item's and shops', the commoner more often.

## Depends on

- `item`, `item_form`, `herb` (`Rgb`), `id`, `rng`, `serde`.

## Used by

- `alchemy` (`Dyeing::of` for a Grind's stacks, `Mordant`), `dye` (`rolled_dye`), `item` (`dye_def.rs`: the Dyestuff and Alum Stone rows), `item_form` (`give_to.rs`, `measure.rs`), `value` (`raw.rs`), `shop` (tailors and herbalists); client `item_art` (`dye.rs`).

## Notes

- Colours, prices and grams are Claude's first guesses; mordants follow the research (without the one it wants, a dye is a quality step poorer: PR 3).
- Elder is the fruit's key here (the elder herb is separate).
