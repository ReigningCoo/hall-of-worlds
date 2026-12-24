# shared: fibre

Raw fibre's data (tailoring plan PR 1): every fibre (14), what thread it spins into, the kept animal it comes from, and its traits for Tailoring's rules (PR 3). Raw fibre items themselves are stock (`shared::stock`'s `Stock::Fibre`); shearing and growing wait for the gathering plan. Plan: `docs/context/design/crafting.md`; research: `research-tailoring.md`.

## Files

- `crates/shared/src/fibre.rs`: the module list and re-exports. Tests in `fibre/tests.rs`.
- `fibre/kind.rs`: `Fibre` and its table (`ROWS`).
- `fibre/traits.rs`: `Ease`.

## Public API

- `Fibre::{SheepWool, LlamaFleece, AlpacaFleece, Mohair, Cashmere, Angora, CamelHair, YakHair, HorseHair, Flax, Hemp, Ramie, Cotton, SilkCocoons}` (`ALL`, `key`, `of_key`, `name`, `of_thread`): `thread()` the material it spins into (one of the thread stock's: Wool, Linen, Hemp, Ramie, Cotton, Silk, Haircloth), `animal()` its `livestock` key (none for plants), `spins()`, `weaves()`, `dyes()` (`Ease`), `fulls()`, `felts()`, `often()` (shops' weight among its thread's fibres), `per_kg()` (fine units, below its thread's).
- `Ease::{Hard, Fair, Easy, Exceptional}`: how readily a step goes.

## Depends on

- `material`, `serde`.

## Used by

- `stock` (`StockForm::fibre`, names, `dev_stock`'s rolled fibre), `value` (`raw.rs`: raw fibre by `per_kg`).

## Notes

- Saved by key in `StockForm::source`; an unknown key names the piece "Raw <material>".
- Prices, shop weights and traits beyond the research's words are Claude's first guesses.
