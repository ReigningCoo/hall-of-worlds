# shared: butchery

Butchering corpses (action feedback plan PR 4, owner 2026-11-28): what a killed animal's corpse holds, how hard each part is to take, the quality each taker gets, and the items parts become. The server keeps corpses and runs the taking (`crates/server/src/corpses`, `connections/butcher.rs`); the client's corpse model and Butcher panel are `client: butcher` (PR 5). Parts decay by `shared::durability` (durability plan PR 2: hides rotting in hours unless salted, meat in days, other parts in a day). Curing, blood (bottled), fattening and antler seasons are left for the later production task.

## Files

- `crates/shared/src/butchery.rs`: the module list and re-exports; `BUTCHERY` (`survival/hunting/butchery`), `CORPSE_LASTS_SECONDS` (an hour), `BODY_LASTS_SECONDS` (a minute: a body with nothing to butcher holding loot, combat feedback plan PR 6; and an animal's that never had parts), `lies_bare(kind)` (an animal, not a person, with nothing to butcher: an eagle, a giant ant), `TAKE_PRACTICE`.
- `butchery/condition.rs`: `Condition { young, old, intact_male }`, `of(animal, id, gender, world_minutes)`, `allows(only)`.
- `butchery/piece.rs`: `Piece` (`Meat`, `Hide`, `Organ(key)`, `Fat(key)`, `Other(key)`), `requirement(young)`, `range(animal, young)`, `is_meat`; the requirement numbers.
- `butchery/naming.rs`: `Piece::name` (cuts by quality, organs after the animal's name, title case); `meat_quality`.
- `butchery/taking.rs`: `Taking::{At(Quality), Beyond}`, `Taking::of`, `quality_by_margin`, `POOR_WITHIN`.
- `butchery/weights.rs`: parts' grams from the live weight (meat 40% of a mammal, 60% of a bird, in cuts of about 5 kg, at most 8; a hide 7%; bones 10%; a young animal's at `YOUNG_YIELD_PERCENT`).
- `butchery/corpse.rs`: `Corpse`, `CorpsePart`, `PartOffer`.
- `butchery/item.rs`: `ButcheredForm`, `new_part_item`, `Item::butchered`; `DRAGON_SCALES`, the one part taken as stock (`Stock::DragonScales`, by weight) and never as a butchered item.

## Public API

- `Corpse { id, animal, young, parts: Vec<CorpsePart { slot, piece, grams }>, coat }` (`coat`: the animal's coat or skin colour, set by the server with `with_coat` from its `Appearance`, none in older saves): `new(carcass, id, weight, condition)` (every part the animal gives: meat cuts, its hide, organs it has (`Only` by `Condition`; a stone only when `id`'s roll is under `livestock::stone_chance`, the same for everyone; never blood), fats not rendered from others, other parts), `offers(butchery%)` and `offer(slot, butchery%)` (`PartOffer { slot, piece, grams, name, taking }`: worked out per taker), `take(slot)` (gone for everyone; slots keep their numbers), `is_empty`, `bare(id)` (a body with nothing to butcher, kept for what it holds: a person's).
- `Piece::requirement(young)`: Butchery % to take it whole: meat 0, a hide 5 (a young one's 15), fats 15, organs `livestock::organ_requirement(base, stone)` (lower base harder; stones 60 more), others by key (bones 0 to sinew 30, else 20). First guesses.
- `Taking::of(butchery, requirement, (lowest, highest))`: more than `POOR_WITHIN` (5) short `Beyond`; short at all `At(Poor)` (damaged); else by the margin (`quality_by_margin`: Common, Uncommon from 10, Rare 25, Epic 45, Legendary 70) kept within the part's range (meat by its cut table, a young one's from `young_lowest`; hides by the table; others Poor to Legendary). Meat's quality then drops to one its table names (`meat_quality`).
- `Condition::of`: young by `Stage`, old in the last quarter of its life cycle (`livestock::age_hours`), an intact male by `Gender::Male` (Neutral animals are castrates); hunted animals are never young or old. `allows` Fattened and GrowingAntlers never yet.
- Items: `new_part_item((animal, coat), part, (name, quality), id, made_at)`: `ItemKind::Meat` for cuts, `ItemKind::AnimalPart` for the rest, with `ItemForm::Butchered(ButcheredForm { animal, piece, name, grams, coat })` (`shape` by weight; `coat` kept from the corpse for drawing hides, hair and fleece). Parts stack by animal, piece, name, quality and cells, each keeping its own grams, coat and clock, the oldest on top; one rotting splits off (owner, 2026-12-15: `shared::item`'s stacks, `durability`'s `rot_off.rs`; tests in `butchery/stack_tests.rs`). No sex organs are parts: intact males keep them, for breeding later (owner, 2026-12-15).

## Depends on

- `livestock` (`Carcass`, `Parts`, `Meat`, `Hide`, `organ_requirement`, `stone_chance`, `age_hours`), `item`, `item_form`, `id`, `gender`.

## Used by

- `protocol` (`PartOffer` in `ButcherNews::Parts`), `cooking` (`Ingredients::of_form`: meat by animal as `Source::Meat`, organs, fats and others by key as `Source::Part`, hides none), `value` (`value/raw.rs`, by the kg per piece), server `corpses` and `connections/butcher.rs`, client `item_art` (placeholder picture) and `butcher` (`PartOffer`, `Taking`).

## Notes

- Everything but stones is always there (owner): decision 9's drop chances became how hard a part is to take (`livestock/drop.rs`).
- Names are English for now, from the tables' words (as `ItemForm::name`).
