# shared: smithing

Smithing (smithing plan, owner 2026-12-01; plan in `docs/context/smithing.md`, research in `research-smithing.md`): one row of steps, as Alchemy's and Woodwork's, each step a tool, drawing on a mix of three general sub-skills and checked against three product ones when a pattern is used. PR 1 is its data: the steps with their tools and skill mixes, the sub-skills' paths, what each metal asks of a smith, the smith's hammer and the carried Small Anvil's limit. Not the rules (PR 2: blanks, quench, alloying, pattern welding, waste and times), the server (PR 3) or the panel (PR 4). The Forge that holds the full anvil, slack tub and grindstone is `crafting_bench`'s (`Craft::Forge`); the tools are items (`item/smithing_def.rs`).

## Files

- `crates/shared/src/smithing.rs`: the module list, re-exports, `SMALL_ANVIL_GRAMS`. Tests in `smithing/tests.rs` (also the Forge, Tin and Zinc ingots and the Cupel's old name).
- `smithing/step.rs`: `Step`.
- `smithing/skills.rs`: the sub-skills' paths, `GENERAL`, `PRODUCTS`.
- `smithing/metal.rs`: `MetalNeeds`, `metal_needs`.
- `smithing/hammer.rs`: `SMITHS_HAMMERS`, `is_smiths_hammer`.

## Public API

- `Step::{Forge, Weld, Swage, Raise, Draw, WeaveMail, Harden, Sharpen, Finish, Fit, Found}` (serde; new ones at the end): `ALL`, `name()` ("Forge", "Weld and fold", ...), `skills()` (the general sub-skills it draws on, the first the most: Forge Power + Precision, Weld, Draw and Weave mail Endurance + Precision, Swage, Harden, Finish and Fit Precision, Raise and Found Power + Endurance, Sharpen Precision + Endurance), `tools()` (the item kinds it needs besides a hammer and tongs: the Anvil for Forge and Weld, or a carried Small Anvil for small pieces; Swage Block, Stakes, Draw Plate, Mail Pliers, Slack Tub, Grindstone, Files, Vise; Found a Crucible and Moulds), `is_hot()` (Forge, Weld, Swage, Harden, Found: a lit forge's heat, never a campfire's), `index()`.
- `SMITHING`, `PRECISION`, `POWER`, `ENDURANCE` (new leaves), `WEAPONSMITHING`, `ARMOURSMITHING`, `BLACKSMITHING` (the old leaves `weapons`, `armour`, `tools`, paths kept so saved practice stays); `GENERAL`, `PRODUCTS`.
- `metal_needs(material) -> Option<MetalNeeds { skill, tools, always_lit }>`: `None` for anything not a metal. Smithing % by melting point and workability (owner's first guesses): tin and lead 0, copper 5, gold and silver 10, zinc and brass 15, bronze 20, iron 25, steel 40, mithril 70 (tools at least Rare), adamantine 90 (tools at least Epic, only at an always-lit forge); a metal not listed yet as iron.
- `SMITHS_HAMMERS` ("Hammer", "Sledgehammer": blunt weapons' rows), `is_smiths_hammer(item)`: as Woodwork's Mallet, the smith's hammer is blunt weapons' rather than an item of its own.
- `SMALL_ANVIL_GRAMS` (500): the most metal the Small Anvil works.

## Depends on

- `item` (`Item`, `ItemKind`, `Quality`), `item_form` (`ItemForm::Blunt`), `material`, `serde`.

## Used by

- Nothing yet: smithing's rules, server and panel come in its PRs 2 to 4.

## Notes

- Alchemy's Crucible became the Cupel ("an alchemist's crucible") in PR 1, so Smithing's `ItemKind::SmithsCrucible` can be called "Crucible"; saves load the old name as the Cupel (serde aliases on `ItemKind`, `alchemy::Apparatus` and `alchemy::FormulaStep`).
- Steps' skill mixes and which are hot are Claude's, accepted with the plan; what each step does to a piece is PR 2's.
