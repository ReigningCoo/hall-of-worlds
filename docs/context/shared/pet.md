# shared: pet

Pets sold by towns (companions plan PR 7, `docs/context/design/social.md`): which animals a town's Inn sells as pets, what each costs, and the stock item standing for one (`ItemKind::Pet`) until it is bought. Not the companion itself (`shared::companion`), nor making one on the server (`companions/bought.rs`).

## Files

- `crates/shared/src/pet.rs`: the module, re-exports.
- `pet/form.rs`: `PET_GRAMS` (the kind's weight; one with a form weighs what its creature does), `PetForm { animal, creature, seed, name }` (`of(def, seed)`: named by `story::animal_name`; `name()` the animal's, `shape()` 2 × 2), `new_pet(animal, id, made_at)`, `Item::pet()`.
- `pet/choose.rs`: `sold(def)` (a `livestock` animal with a creature kind, never an insect), `animal_for(biome, seed)` (by `Pet::often`'s weights, kept in the biome where any is, else any).
- `pet/price.rs`: `WORTH` (copper by animal, a first guess), `copper`, `fine` (what `value::each` gives a pet).

## Public API

- `PetForm`, `PET_GRAMS`, `new_pet`, `Item::pet`, `sold`, `animal_for`, `copper`, `fine`.

## Depends on

- `livestock` (the animals, `Pet::often`, `kept`), `creature` (`CreatureKind`), `story` (`animal_name`), `climate` (`Biome`), `item`, `rng`, `value` (`FINE_PER_COPPER`).

## Used by

- `item_form` (`ItemForm::Pet`), `item` (`ItemKind::Pet`'s def), `value` (`each`), `produce` (`suit_to_place`), `shop` (`sells`: Inns), `trade` (`Completed::pets`); server `companions/bought.rs`; client `item_art`'s `pet.rs`.

## Notes

- Dogs and cats aren't sold: `livestock` has no creature kinds for them yet.
- A pet's seed becomes its companion's, so its picture in the shop is the animal it will be.
