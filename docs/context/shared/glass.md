# shared: glass

Glass's goods (glass and pottery plan PR 1, owner 2026-12-01): the colours glass stock comes in and the colourants that make them. The Glassblowing rules (melting, blowing, annealing) are `shared::glassblowing` (PR 2). Glass itself is stock (`shared::stock`'s `Stock::Glass`), its colour by key in `StockForm::source`. Plan: `C:/Users/rycoc/.claude/plans/glass-pottery-code.md`; research `glass-pottery-research.md` in the Crafting chats' notes.

## Files

- `crates/shared/src/glass.rs`: the module list and re-exports; `SAND_GRAMS` (1 kg), `SODA_GRAMS` (500 g), `LIME_GRAMS` (250 g). Tests in `glass/tests.rs`.
- `glass/colour.rs`: `GlassColour`, a row per colour.
- `glass/colourant.rs`: `Colourant`, `ColourantForm`, `dev_colourant`, `new_colourant`, `Item::colourant`.

## Public API

- `GlassColour` (Green, Clear, Crystal, Blue, Amber, Purple, Turquoise, OpaqueWhite, Ruby; `ALL`): `key` / `of_key` (as `StockForm::source` keeps it), `name` ("Opaque White"), `colour` (`herb::Rgb`), `alpha` (0 clear to 255 opaque), `value_percent` (of plain green glass: crystal 400, ruby 1000), `often` (glassworks' odds).
- `Colourant` (Cobalt, CopperOxide, Manganese, IronOxide, TinOxide, Antimony; `ALL`): `name`, `glass` (the colour it gives a melt), `colour` (the powder's), `grams` (50), `per_kg`, `often`. `ColourantForm { colourant }` (`ItemForm::Colourant`, `ItemKind::Colourant`: counted, no quality, stacking by colourant). `dev_colourant(seed)`, `new_colourant(colourant, count, id, made_at)`.
- Sand, Soda and Lime are `ItemKind`s of their own (counted, no quality, no form, `item/glass_def.rs`); wood ash for forest glass is the existing Ash, lead for crystal a Lead ingot, gold for ruby a Gold ingot (PR 2 decides how much).

## Depends on

- `herb` (`Rgb`), `item`, `item_form`, `rng`, `id`, `serde`.

## Used by

- `stock` (glass's colour, `glass_colour`), `item` (the kinds' rows), `item_form` (`give_form_to`), `value` (colourants and the batch in `raw.rs`, glass by `value_percent`), `shop` (glassworks and potters), `glassblowing` (melting and blowing: colours, colourants, the batch's grams), client `item_art` (`kiln_goods.rs`, `stock_glass.rs`).

## Notes

- Cullet (broken glass for remelting) is any Glass stock: no item of its own.
- Colours, worth and odds are Claude's first guesses.
