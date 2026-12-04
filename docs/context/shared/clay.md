# shared: clay

Pottery's goods (glass and pottery plan PR 1, owner 2026-12-01): clay bodies, Grog and glazes. Not the Pottery rules (wedging, throwing, glazing, firing), which are PR 3's. Clay itself is stock (`shared::stock`'s `Stock::Clay`), its body the material it fires into. Plan: `C:/Users/rycoc/.claude/plans/glass-pottery-code.md`.

## Files

- `crates/shared/src/clay.rs`: the module list and re-exports; `BODIES` (Earthenware, Stoneware, Porcelain), `GROG_GRAMS` (500 g). Tests in `clay/tests.rs`.
- `clay/glaze.rs`: `Glaze`, `GlazeForm`, `dev_glaze`, `new_glaze`, `Item::glaze`.

## Public API

- `BODIES`: the `material::Category::Ceramic` materials clay fires into, plainest first.
- `Glaze` (Lead, Tin, Celadon; `ALL`): `name` ("Lead Glaze"), `colour` (fired), `suits(body)` (celadon only on stoneware or porcelain), `grams` (a 500 g pot), `per_kg`, `often`. `GlazeForm { glaze }` (`ItemForm::Glaze`, `ItemKind::Glaze`: counted, no quality, stacking by glaze). `dev_glaze(seed)`, `new_glaze(glaze, count, id, made_at)`.
- Grog is an `ItemKind` of its own (counted, no quality, no form); temper is Grog or Sand (`shared::glass`); ash and salt glazes are the existing Ash and Salt items.

## Depends on

- `herb` (`Rgb`), `material`, `item`, `item_form`, `rng`, `id`, `serde`.

## Used by

- `stock` (`Stock::Clay`'s materials), `item` (the kinds' rows), `item_form` (`give_form_to`), `value` (`raw.rs`), `shop` (potters), client `item_art` (`kiln_goods.rs`).
