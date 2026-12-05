# shared: durability

How good an item is now compared with perfect (durability plan, `docs/context/durability.md`): a `Condition` with a ceiling on every item, the rules for how each kind wears and decays, the effectiveness curve, hardness and toughness. PR 1 of 7: nothing changes an item's condition yet; decay's clocks (PR 2), wear (PRs 3 and 4) and repair (PR 5) build on this.

## Files

- `crates/shared/src/durability.rs`: the module list and re-exports. Tests in `durability/tests.rs`.
- `durability/condition.rs`: `Condition { now, ceiling }` in hundredths of a percent, `FULL` (10 000); `new` (clamped, `now` never above `ceiling`), `PERFECT` (the default: old saves), `is_perfect`, `is_broken` (0%), `effectiveness`, `joined` (counted stacks: the count-weighted average, rounded down), `joined_by_grams` (stock).
- `durability/effect.rs`: `effectiveness(condition)`: `1 − (1 − c)²` in whole hundredths (75% works at 93.75%, 50% at 75%, 25% at 43.75%, 0 broken). Colours follow it.
- `durability/hardness.rs`: `hardness(material)` (steel 100: adamantine 200, mithril 150, iron 80, bronze 70, leather 30, wood 25, cloth `SOFT` 10; others by category), `toughness(quality)` (Common 100, 15 a step, Poor 85).
- `durability/wears.rs`: `Wears` (Weapon, Armour, Shield, Tool, Footwear, Clothes, Bag), `wears(kind)`: by category, so every kind is decided; ammunition (its own `damaged` flag), jewellery, food, valuables, materials, furniture, casks, vessels, bottles and keys don't wear; every carried tool of every craft does.
- `durability/spoil.rs`: `Spoils` (RottenFood, Waste, SpoiledPotion), `DecayRule { seconds, spoils }`, `decay_rule(item)`: meat 2 days, hides `livestock::HIDE_ROTS_AFTER_SECONDS`, other animal parts a day, fruit, vegetables and fungi a week, eggs 3 weeks, dishes and intermediates 3 days, bread 5, dwarven bread 90, herbs 14, ointments and pastes 30, potions 60 (first guesses; flour, yeast, casks and vessels none).
- `durability/rules.rs`: `Rules { wear, decay }`, `WearRule { wears, hardness, toughness }`, `rules(item)`: by kind, main material (`value::main_material`) and quality (decay's seconds × toughness ÷ 100).

## Public API

- `Item::condition` (`shared::item`), `Condition`, `FULL`, `effectiveness`, `rules`, `Rules`, `WearRule`, `DecayRule`, `Spoils`, `Wears`, `wears`, `decay_rule`, `hardness`, `toughness`, `SOFT`.

## Depends on

- `shared::item`, `material`, `value` (`main_material`), `butchery` (`Piece`), `livestock` (`HIDE_ROTS_AFTER_SECONDS`), `potion`.

## Used by

- `shared::item` (stacks: counted kinds and stock join at the average, compared without it; single items with different conditions don't stack), `shared::value` (× condition), client `item_popup` (the condition line), `widgets` (the grids' bar and crack), `common` (`condition_colour`), the server's debug API (`server.condition`).

## Notes

- Owner's decisions: wear lowers only `now` and is repairable to the ceiling; decay lowers both and is never undone; at 0% a wearable item is broken but repairable; improving clocks (ageing, seasoning, resting) are separate and shown apart; nothing decays while still maturing (PR 2).
- The curve's power is 2 (owner's plan); whether 50% should work at about 80% (a power of 2.3) is still the owner's call.
- `Condition` is always written in saves and messages (postcard can't skip fields); a save without it reads as perfect.
