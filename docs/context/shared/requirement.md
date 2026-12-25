# shared: requirement

What an item asks of whoever uses it, and how well it works for someone who falls short. Never a refusal for attributes: items work less well. Not the bonuses themselves (`bonus`) nor showing the lines (client `item_popup`).

## Files

- `crates/shared/src/requirement.rs`: the module list, re-exports. Tests.
- `requirement/kind.rs`: `Requirement::{Attribute { attribute, min }, Skill { id, min }, Kinds(..)}` (`met_by`, `suits(kind)`), `item_requirements(item)`.
- `requirement/armour.rs`: armour's, by milligrams per cm² covered: `mg_at_reference`, `milligrams_per_cm2`, `needs_agility`, `requirement_for`, `REFERENCE_MG`, `AGILITY_AND_STRENGTH_ABOVE`, `NON_METAL_PLATE_MG`.
- `requirement/effectiveness.rs`: `factor_for`, `effectiveness`, `effective_bonuses`, `worn_bonuses` (crate only: the same without what the item asks, for `Inventory::worn_totals`), `FULL`.

## Public API

- `item_requirements(item)`: armour's (below), a bow's or crossbow's Strength by its draw (`ranged::RangedForm::strength_asked`, `docs/context/shared/ranged.md`), a shield's Strength by its weight (`shield::ShieldForm::strength_asked`: 40 + 15 a kg, checked before armour's, as shields are Armour), and `Kinds` for food that suits only some kinds (`bonus::food`: Dwarven Bread, Raw Meat). `Skill` is for later. `met_by` and `effectiveness` count `Skill` and `Kinds` as met; `suits(kind)` checks `Kinds` (anyone suits the others).
- `effectiveness(requirements, attributes)`: thousandths (`FULL` 1000); per attribute `factor_for(min, value)` = (value − min/2) ÷ (min/2), clamped 0..1000; the lowest counts.
- `effective_bonuses(item, attributes)`: `bonus::item_bonuses` with every good amount × the factor (footwear's and clothes' also × `durability::effectiveness` as they wear, durability plan PR 4), bad ones in full (negative, or positive where `Stat::worse_when_higher`, a slung shield's slower moves; less harm taken is a good one). `Sheet::totals` uses it, so players (server `connections/bonuses.rs`), mobs (`entities/made.rs`) and the client's sheet all follow it.

## Depends on

- `bonus` (`item_bonuses`, `Bonus`, `Amount`, `food`), `armour` (`Construction`), `item`, `item_form`, `material` (`density`, `Category`), `sheet` (`Attribute`, `Attributes`), `skill` (`SkillId`), `creature` (`CreatureKind`), `ranged` (`RangedForm`), `shield` (`ShieldForm`).

## Used by

- `protection` (`effectiveness` scales armour's reduction), `sheet` (`Sheet::totals`, `attributes_without_worn`), client `item_popup` (requirement lines), server `entities/suited.rs` (mobs' armour made again when it works at under half for them).

## Notes

- Armour (owner, 2026-11-14): by mg per cm² covered, which depends only on construction and material, so every piece of a set and every size asks the same. Each construction's figure at a reference density is arm armour's table (plate 870, mail 750, ring mail 400, mail and plate 800, splint 600, other plates 1000 at steel; leather 400 at hardened leather; padding 220 at linen; woven 480 at rattan), scaled by the material's density. A metal construction in a non-metal (horn scales, leather lamellae, wooden slats) is that material 6 mm thick (`NON_METAL_PLATE_MG`). This replaced the brief's weight ÷ area per piece: torso plate is modelled at 2.5 mm against 1 mm on the limbs, so per-piece figures would split sets.
- Padding, leather, mail and ring mail ask Agility; anything else Strength; over 600 mg/cm² both. The amount is in step with mg/cm², steel plate's 870 asking 110 (first guesses).
- Requirements are checked against the wearer's attributes with effects but not other worn items (`Sheet::attributes_without_worn`), so nothing loops.
- Armour's reductions in combat (`shared::protection`) are scaled by the same factor (`guards_at`), as is the Toughness bonus.
