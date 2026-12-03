# shared: sheath

Sheaths, scabbards and frogs (leatherwork plan PR 1, owner's decision 2026-12-01): weapons' holders hung from the belt, keeping a weapon to hand with the hands free. What each takes, how long it is, what it is made of, its name, cells and weight, and rolling one. Drawing a weapon from one is the plan's PR 2; Leatherwork making them is its PRs 3 to 6.

## Files

- `crates/shared/src/sheath.rs`: the module list, re-exports and `HUNG_MOST` (2: a sword and a dagger, Claude's default for the owner to change). Tests in `sheath/tests.rs` (rolling, fitting, hanging from the belt). In `sheath/`:
  - `hanger.rs`: `Hanger` (Sheath, Scabbard, Frog; one `ItemKind` each), `kind`, `of`, `for_weapon`, `takes_kind` (the kind's `ContainerDef::only`), `lengths` (sheaths 10 to 35 cm and scabbards 40 to 100 cm in 5 cm steps, frogs 40 to 90 cm in 10 cm steps), `noun`.
  - `form.rs`: `SheathForm { hanger, length, leather, wood, fittings }`, `name` ("Leather Sheath", "Wooden Scabbard", "Brass-fitted Scabbard", a fitted frog "Iron Hanger"), `shape` (a frog 1 × 1, else a cell a 20 cm of its length, as weapons), `grams`, `grams_at(size)`, `materials`.
  - `fit.rs`: `takes(holder, weapon)` (the move rule `Inventory::may_hold` asks for a holder's grid: same `made.size`, one weapon, `fits`), `fits(form, weapon)`.
  - `roll.rs`: `roll_sheath(rng, hanger, quality, material)` (Give Item and shops through `item_form::give_form_to`; a leather, a core's wood or the fittings' metal as asked), `sheath_for(rng, weapon, quality)` (one made to fit, rounded up to a length it is made in), `materials(hanger)` (Give Item's list).

## Public API

- `Hanger`, `SheathForm`, `HUNG_MOST`, `takes`, `fits`, `roll_sheath`, `sheath_for`, `materials`.
- In `item` (see `item.md`): `ItemKind::{Sheath, Scabbard, Frog}` (`sheath_def.rs`, `is_hanger`), `ItemForm::Sheath`, `ContainerDef::hangs`, `Inventory::{slots_for, tied_in, belt_holds_tied}`, `item::hangs_from_belt`.

## Depends on

- `item`, `item_form`, `blade` (`Hands`, `Attachment`), `blunt` (its form's `hands` and `handle`), `material`, `creature` (`Size`), `rng`.

## Used by

- `item` (`may_hold`, tying, `sheath_def.rs`), `item_form` (`give_to.rs`, `choices.rs`, `measure.rs`), `wear` (`shown`: hung holders drawn last), `value` (by its leather), `shop` (`sells.rs`); client `item_art` (`sheath.rs`: pictures, hung at the hips) and `inventory` (the Weapons places).

## Notes

- Fitting: a sheath takes knives and daggers, a scabbard short swords, swords and longswords, by the blade's length: at most the holder's, and no more than a quarter of it (at least 5 cm) shorter. A frog takes one-handed axes, maces and hammers by the haft: at most its length, the head stopping it. Nothing held in both hands, nothing on a shaft (an axe's haft is fine for a frog), and only a weapon made for the same size of wielder (`made.size`). A holder's grid is 2 × 8 with room for one (`most`), and its cells never limit what goes in (`may_hold` skips `smaller_than` for it).
- Hanging: tied with `tie_bag` like a holder, in a place of its own, `slot` counting the hung ones alone: never a bag slot, up to `HUNG_MOST` with any belt (none without), two alike allowed, tied with its weapon in it. A belt can't come off while anything hangs from it (`belt_holds_tied`). `Inventory::bag_slots` keeps both, the tied bags' order and the hung ones' each their own (`tied_in`).
- Made: leather (Leather, Hardened Leather, Buff Leather), now and then a wooden core (not a frog), metal fittings more often the better made (silver from Rare, gold from Epic). Weights are first guesses: about 35 g of leather a 10 cm, a core 30 g, fittings 40 to 120 g.
- Drawn on a creature's model at the hips (`item_art::sheath::hung_on`), the first on the left, from `Inventory::shown`.
