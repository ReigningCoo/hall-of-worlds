# shared: dye

Dye (tailoring plan PR 2, `docs/context/design/crafting.md`): the liquid dyestuffs are made into in the Alchemy panel (`shared::alchemy`'s Grind), kept in bottles, vessels and casks as `potion::Liquid::Dye`, a colour as whole numbers and whether it is fixed; dyes poured together blend by the millilitre (the Pour rule); colours named by the nearest of a list of dyers' names, as garments' blended colours are (`armour::Dye::Blend`). Dyeing cloth with it is PR 3.

## Files

- `crates/shared/src/dye.rs`: the module list and re-exports. Tests in `dye/tests.rs`.
- `dye/tint.rs`: `Tint`.
- `dye/names.rs`: `COLOUR_NAMES`, `colour_name`.
- `dye/roll.rs`: `rolled_dye`.

## Public API

- `Tint { colour: herb::Rgb, fixed }`: `name()` ("Indigo Dye", "Unfixed Indigo Dye"), `blend(ml, other, other_ml)` (each channel averaged by the ml, nearest, halves up; fixed only if both were).
- `COLOUR_NAMES` (24: White to Sage), `colour_name(rgb)`: the nearest by squared distance, the first on a tie.
- `rolled_dye(rng)`: Give Item's (`LiquidKind::Dye`): a fixed dye in any dyestuff's or dye plant's colour (`Dyestuff::every_dyeing`).

## Depends on

- `herb` (`Rgb`), `dyestuff` (`every_dyeing`), `potion` (`Liquid`), `rng`, `serde`.

## Used by

- `potion` (`Liquid::Dye`, `LiquidKind::Dye`), `pour` (blending), `alchemy` (`Product::Dye`), `armour` (`Dye::Blend`'s name), `value` (a litre's worth), `potion`/`cask`/`vessel` rolls; client `item_art` (a dye bottle in its colour), `alchemy` (the product's words).

## Notes

- Claude's first guesses for the owner to tune: the names and where each sits; an unfixed dye poured into a fixed one makes the whole unfixed.
