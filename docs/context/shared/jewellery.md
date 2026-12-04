# shared: jewellery

Jewellery's own data and, from jewellery plan PR 2, its rules: the eight tools with their sub-skills under Crafting › Jewellery, and learning them by carrying a tool. Not the benches (`crafting_bench`'s Jeweller's Bench and Lapidary Wheel), gems' hardness (`material::Material::hardness`) or the abrasives (`stock::Stock::Abrasive`). Plan: `docs/context/jewellery.md`.

## Files

- `crates/shared/src/jewellery.rs`: the module list and re-exports. Tests in `jewellery/tests.rs` (the tools and learning, and PR 1's data elsewhere: ring metals, hardness and Cabochon, abrasives, benches, shops).
- `jewellery/tool.rs`: `Tool`.
- `jewellery/skills.rs`: the sub-skills' paths.
- `jewellery/learn.rs`: `learn_sub_skills`.

## Public API

- `Tool::{Crucible, DrawPlate, Hammer, Pliers, Blowpipe, Graver, Burnisher, Lap}` (serde; new ones at the end): `ALL`, `name()` ("Crucible", "Draw Plate", "Jeweller's Hammer", ...), `sub_skill()`, `item()` (Smithing's `SmithsCrucible` and `DrawPlate`, the five `ItemKind`s of its own; `None` for the Lap, a Lapidary Wheel's own), `needs_heat()` (the Crucible and Blowpipe), `of_item`, `index`.
- `JEWELLERY` and the eight sub-skills' paths `CASTING`, `WIREDRAWING`, `FORMING`, `LINKING`, `SOLDERING`, `ENGRAVING`, `BURNISHING`, `GEM_CUTTING` (`crafting/jewellery/gemcutting`), `SUB_SKILLS` in `Tool::ALL`'s order.
- `learn_sub_skills(carried, skills)`: the sub-skill of every tool item carried and not yet known; whether any was new (the server's `connections/learn_carried.rs`).

## Depends on

- `item` (`Inventory::count_of`, `ItemKind`), `skill`.

## Used by

- `crafting_bench` (`JEWELLERS_BENCH_TOOLS` names the same items), the server (`learn_by_carrying`).

## Notes

- Gem Cutting is learned on first using a Lapidary Wheel (the server, PR 3), as its Lap is no item.
