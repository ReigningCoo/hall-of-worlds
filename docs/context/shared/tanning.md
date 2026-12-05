# shared: tanning

Tanning (leatherwork plan PR 3, owner 2026-12-01: shortened to one step and a wait): an unrotted hide goes into a Tannery's Vat (`crafting_bench::Craft::Tannery`, its own, as a hearth's Oven) with what goes in with it, and after a wait on world time comes out as leather stock (`shared::stock`) whose tannage is decided by what went in. The server keeps soaking hides in each Tannery's Vat and runs them on world time (PR 5, `connections/leatherwork.rs`); the panel is PR 6's (`client: leatherwork`). The Leatherworker's Bench and its goods are PR 4. Plan: `C:/Users/rycoc/.claude/plans/leatherwork-code.md`.

## Files

- `crates/shared/src/tanning.rs`: the module list, re-exports, `LEATHERWORK`, `TANNING`, `TANBARK_GRAMS`, `ALUM_GRAMS`, `TAN_PRACTICE`. Tests in `tanning/tests.rs`.
- `tanning/agent.rs`: `Agent`, `OIL_GRAMS`, `grams_each`, `grams_in`.
- `tanning/hide.rs`: `TanHide`, `rotten`.
- `tanning/tannage.rs`: `tannage`, `wait_minutes`, `yield_percent`, `HOUR_MINUTES`.
- `tanning/check.rs`: `Tanning`, `TanRefused`, `TanChecked`, `Taken`.
- `tanning/plan.rs`: `plan_tanning`, `rolled`, `WORK_STEPS`.
- `tanning/soak.rs`: `Soaking`.
- `tanning/vat.rs` (PR 5): `VatHide`, `VAT_HIDES`, `seen_in`, `has_room`, `take_ready`.

## Public API

- `Agent::{Tanbark, Alum, Salt, Flour, Egg, Brain, Oil, Ash}` (`ALL`, `of(item)`: the new `ItemKind::Tanbark` and `Alum`, Salt, Flour, Egg, Ash, a bottle of any oil, an animal part that is the brain organ or any fat (as Oil)); `per_kg()`: grams a kilogram of hide needs (bark 500, alum, salt and oil 50, flour and ash 100, egg 55, brain 15); `needed(hide_grams)`. `grams_each(item)` (a bottle's `OIL_GRAMS` 100, else its weight), `grams_in(item)` (× its count).
- `TanHide::of(item)`: a butchered `Piece::Hide` from an animal with a hide: its key, `livestock::Cure`, grams and quality (`Item::material_quality`: a step worse below 75% fresh, as any decaying material). `rotten(item)`: its decay clock (`shared::durability`, PR 2 of that plan: `livestock::HIDE_ROTS_AFTER_SECONDS` carried or lying, salting stopping it) has run out; the server turns one at 0% into Waste, so this catches one not yet settled.
- `tannage(cure, agents, parchment) -> Result<Material, TanRefused>`, by exactly the set of agents: Tanbark Leather; Alum, Salt, Flour and Egg Suede; Brain or Oil Buff Leather; a pelt with Alum Fur (`NotPelt` for a scraped hide); Ash Rawhide, or Parchment when asked; anything else (or Parchment asked without Ash) `Mixture`. `wait_minutes(tannage)`: Leather 72 game hours, Suede and Fur 24, Buff 12, Rawhide and Parchment 6. `yield_percent(tannage)`: Fur 60, Leather and Buff 50, Suede and Rawhide 45, Parchment 30.
- `Tanning { hide, agents, parchment, rotten }.check() -> Result<TanChecked { hide, tannage, grams, wait, taken: Vec<Taken { index, count }> }, TanRefused::{NotHide, Rotten, NotAgent(index), Mixture, NotPelt, TooLittle(Agent)}>`: just enough of each stack taken in order (a brain or fat whole), the leather's grams by the yield.
- `plan_tanning(hide_quality, skills) -> craft::Planned`: the chance by Leatherwork for one step (always certain on the shared sums), the history the Vat's bench step (`WorkHistory::add_bench_step(Craft::Tannery, ..)`) counted `WORK_STEPS` (3) times so Tanning can move quality, the hide's quality with the bench's 10%. `rolled` is `craft::outcome`.
- `Soaking { animal, tannage, grams, quality, ready }` (serde, for the server's Vat): `start(checked, quality, now)`, `is_ready(now)`, `minutes_left(now)`, `leather(made_at, new_id)`: pieces of leather stock no heavier than `Stock::most_grams` (10 kg), named by the animal ("Cow Leather"); nothing when spoilt (`quality` none).
- The Vat (PR 5): `VatHide { owner, soaking }` kept on a Tannery's `crafting_bench::BenchTools::vat`; `owner` only in a town's virtual Vat (each character sees and takes only their own; a real one's are anyone's). `VAT_HIDES` (4) a Vat, a town's each. `seen_in(vat, character)`, `has_room`, `take_ready(vat, character, now)` (every ready hide they see, out).
- `LEATHERWORK`, `TANNING` (paths), `TANBARK_GRAMS` (250), `ALUM_GRAMS` (50), `TAN_PRACTICE` (8).

## Depends on

- `item`, `butchery` (`ButcheredForm`, `Piece`), `livestock` (`Carcass`, `Cure`, `HIDE_ROTS_AFTER_SECONDS`), `potion` (`Liquid::Oil`), `material`, `stock` (`StockForm`, `new_item`), `craft` (sums, `WorkHistory`, `Planned`), `crafting_bench` (`Craft::Tannery`), `herb` (skill values), `skill`, `id`, `serde`.

## Used by

- `item` (`tanning_def.rs`: Tanbark and Alum rows), `value` (`raw.rs`), `shop` (leatherworkers sell Tanbark and Alum); client `item_art` (`tanning.rs`). `leatherwork` (the order checks a tanning, PR 5), `crafting_bench` (`BenchTools::vat`), `protocol` (`BenchNews::Vat`, `Leathered`), the server (`connections/leatherwork/`). The panel (PR 6, `client: leatherwork`: the Vat as a step, its hides listed).

## Notes

- Claude's first guesses for the owner to tune: every amount, wait and yield; `WORK_STEPS`; Fur needing Alum alone (no salt); a brain or oil, not both; any fat counting as oil; Ash standing in for lime (no lime item yet).
- Claude's choices in PR 5: a hide rots by game time (7 game hours), salting not yet stopping it; four hides a Vat.
- Tanning never fails outright (one step is within anyone's steps); skill shows in quality. A spoilt `Soaking` exists for a roll the server may still make.
