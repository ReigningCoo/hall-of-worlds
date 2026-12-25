# shared: tack

Pets' tack (companions' home plan PR 9, `docs/context/design/social.md`): collars, panniers and saddles a beast wears, each a container whose pack is all a pet carries. Not the companion (`shared::companion`), nor riding or Carry (left for later).

## Files

- `crates/shared/src/tack.rs`: `Tack` (Collar, Belt (panniers), Saddle; `ALL`, `of(kind)`, `kind()`), `Item::tack`, re-exports.
- `tack/fits.rs`: `SADDLED` (the animals a saddle goes on), `may_wear(creature, tack)` (beasts of Small size or larger, never people, taurs or swimmers), `refused_for` (the place `wear` refuses it at).
- `tack/form.rs`: `TackForm { tack, leather }` (`grams_at(size)`: the kind's weight by the size's quarters), `TACK_LEATHERS` (what it may be made of, `choices`' too), `roll_form`, `roll_size` (one of its `PACK_LIMITS` sizes).
- `tack/pack.rs`: `PACK_LIMITS` (grid and most weight by piece and size), `pack_grid(tack, size)` (nearest row at or below, else the smallest), `Inventory::as_pet` (no own grid once empty), `Inventory::worn_pack`.
- `tack/put_on.rs`: `Inventory::put_on_tack` (the old piece handed back whole, the new one locked on).

## Public API

- `Tack`, `TackForm`, `SADDLED`, `PACK_LIMITS`, `may_wear`, `refused_for`, `pack_grid`, `roll_form`, `roll_size`, `Item::tack`, `Inventory::{as_pet, worn_pack, put_on_tack}`.

## Depends on

- `item` (`ItemKind`, `ContainerDef`, `Inventory`), `creature` (`CreatureKind`, `Size`, `Location`), `body` (`Beast`), `swim`, `material`, `rng`, `wear` (`WearRefused`).

## Used by

- `item` (the kinds' defs in `tack_def.rs`, `Item::container`, `Inventory::route_for` giving into a worn pack), `item_form` (`ItemForm::Tack`, Give Item's), `wear` (`check_wear_new` refusing, one piece at a time in `clash`; `drawn_worn`), `leatherwork` (`PRODUCTS`), `shop` (Inns); server `entities/companion/made.rs`, `gear_trade.rs`; client `item_art` (`tack.rs`, `body/tack.rs`), `companions`' `sheet/read.rs`.

## Notes

- Panniers were the Pack Belt until animal models plan PR 4: `Tack::Belt` and `ItemKind::PackBelt` keep that name, as saves do, so an old belt loads as Panniers with its contents.
- Pack sizes, weight limits and weights are Claude's first guesses.
- A pet made before PR 9 keeps its own grid until it is emptied.
