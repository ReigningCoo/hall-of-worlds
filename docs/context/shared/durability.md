# shared: durability

How good an item is now compared with perfect (durability plan, `docs/context/durability.md`): a `Condition` with a ceiling on every item, the rules for how each kind wears and decays, the effectiveness curve, hardness and toughness. PR 1 of 7 is the core; PR 2 is decay (its clock, preserving, spoiling, salting, and what it does to food and materials); wear (PRs 3 and 4) and repair (PR 5) build on these.

## Files

- `crates/shared/src/durability.rs`: the module list and re-exports. Tests in `durability/tests.rs`.
- `durability/condition.rs`: `Condition { now, ceiling }` in hundredths of a percent, `FULL` (10 000); `new` (clamped, `now` never above `ceiling`), `PERFECT` (the default: old saves), `is_perfect`, `is_broken` (0%), `effectiveness`, `joined` (counted stacks: the count-weighted average, rounded down), `joined_by_grams` (stock).
- `durability/effect.rs`: `effectiveness(condition)`: `1 − (1 − c)²` in whole hundredths (75% works at 93.75%, 50% at 75%, 25% at 43.75%, 0 broken). Colours follow it.
- `durability/hardness.rs`: `hardness(material)` (steel 100: adamantine 200, mithril 150, iron 80, bronze 70, leather 30, wood 25, cloth `SOFT` 10; others by category), `toughness(quality)` (Common 100, 15 a step, Poor 85).
- `durability/wears.rs`: `Wears` (Weapon, Armour, Shield, Tool, Footwear, Clothes, Bag), `wears(kind)`: by category, so every kind is decided; ammunition (its own `damaged` flag), jewellery, food, valuables, materials, furniture, casks, vessels, bottles and keys don't wear; every carried tool of every craft does.
- `durability/spoil.rs`: `Spoils` (RottenFood, Waste, SpoiledPotion), `DecayRule { seconds, warmth, spoils }` (`warmth`: what rots, paced by `food::warmth_percent`; ointments, pastes and potions not), `decay_rule(item)`: meat 2 days, hides `livestock::HIDE_ROTS_AFTER_SECONDS`, other animal parts a day, fruit, vegetables and fungi a week, eggs 3 weeks, dishes and intermediates 3 days, bread 5, dwarven bread 90, herbs 14, ointments and pastes 30, potions 60 (first guesses; flour, yeast, casks and vessels none).
- `durability/clock.rs` (PR 2): `Decay { part, lying_since, salted }` on every item (`Item::decay`), `Decayed { spoiled, hour_passed }` (`seen`); `Item::decay(secs, now, celsius)` (carried playtime, or the time it lay since picked up), `lay_decay_down(now)`, `settle_lying_decay(now, celsius)`, `Inventory::decay(secs, now)` (at `CARRIED_CELSIUS`); each hundredth goes after lifetime ÷ `FULL` seconds at the usual pace, lowering now and ceiling; a stack reaching 0% spoils whole. Decay tests in `durability/decay_tests.rs`.
- `durability/preserve.rs` (PR 2): `lifetime(item) -> Option<Life { seconds, warmth }>` (none while `maturing`, or a salted hide), `maturing` (a rest clock still changing it: proving, turning, ageing not yet done), `PRESERVED_TIMES` (10: salted, dried noodles, finished cheese, miso, moromi), `is_hide`, `saltable` (unsalted meat or raw hide).
- `durability/spoiled.rs` (PR 2): `SpoiledForm { spoils, grams, width, height }` (`ItemForm::Spoiled`, `Item::spoiled`), `spoil(item)`: a stack becomes one `ItemKind::Spoiled` item keeping its id, size, weight and cells.
- `durability/fresh.rs` (PR 2): `material_steps`, `as_material`, `Item::material_quality` (a step worse below 75%, 50%, 25%; used by `craft::least_material_quality`, Cooking's order, Alchemy's herb and oil stacks, tanning's hide); `freshened`, `freshen` (eaten effects' time × condition, poisons and the ink cap's window kept).
- `durability/salt.rs` (PR 2): `salt_needed` (`food::SALTED_PERCENT` of the weight in `alchemy::SALT_GRAMS` Salt, at least one), `Inventory::check_salt`, `salt` (`ClientMessage::Salt`), `SaltRefused`.
- `durability/rules.rs`: `Rules { wear, decay }`, `WearRule { wears, hardness, toughness }`, `rules(item)`: by kind, main material (`value::main_material`) and quality (decay's seconds × toughness ÷ 100).

## Public API

- `Item::condition` (`shared::item`), `Condition`, `FULL`, `effectiveness`, `rules`, `Rules`, `WearRule`, `DecayRule`, `Spoils`, `Wears`, `wears`, `decay_rule`, `hardness`, `toughness`, `SOFT`.
- PR 2: `Item::decay`, `Decay`, `Decayed`, `Life`, `lifetime`, `maturing`, `PRESERVED_TIMES`, `is_hide`, `saltable`, `SpoiledForm`, `spoil`, `Item::spoiled`, `material_steps`, `as_material`, `Item::material_quality`, `freshened`, `freshen`, `salt_needed`, `SaltRefused`, `Inventory::{decay, check_salt, salt}`.

## Depends on

- `shared::item`, `material`, `value` (`main_material`), `butchery` (`Piece`), `livestock` (`HIDE_ROTS_AFTER_SECONDS`), `potion`; PR 2: `food` (`warmth_percent`, `CARRIED_CELSIUS`, `Curve`, `Rest`, `SALTED_PERCENT`), `alchemy` (`SALT_GRAMS`), `bonus` (`Effect`, `Source`).

## Used by

- `shared::item` (stacks: counted kinds and stock join at the average, compared without it; single items with different conditions don't stack), `shared::value` (× condition), client `item_popup` (the condition line), `widgets` (the grids' bar and crack), `common` (`condition_colour`), the server's debug API (`server.condition`). PR 2: `craft`, `cooking`, `brewing`, `tanning` (`material_quality`, `rotten`), the server (`playtime.rs`, `ground/`, benches' storage, eating and drinking, `connections/answer_items/salt.rs`), client `inventory` (`Target::Salt`), `item_art` (`spoiled.rs`), `item_popup` (freshness).

## Notes

- Owner's decisions: wear lowers only `now` and is repairable to the ceiling; decay lowers both and is never undone; at 0% a wearable item is broken but repairable; improving clocks (ageing, seasoning, resting) are separate and shown apart; nothing decays while still maturing (PR 2).
- Decay is not undone and lowers the ceiling with the condition. Items in chests and wardrobes, on racks and on bench tools other than storage aren't stamped or settled, so they don't decay yet. Opened drinks still turn to vinegar by their own rule (a change of the liquid in a cask or vessel, which don't decay).
- The curve's power is 2 (owner's plan); whether 50% should work at about 80% (a power of 2.3) is still the owner's call.
- `Condition` is always written in saves and messages (postcard can't skip fields); a save without it reads as perfect.
