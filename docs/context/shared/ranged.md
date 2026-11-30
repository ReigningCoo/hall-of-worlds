# shared: ranged

Ranged weapons shot or thrown by muscle alone (ranged weapons plan PR 1, `docs/context/ranged-weapons.md`): bows, crossbows, slings and staff slings, darts, throwing clubs, boomerangs, bolas, throwing nets, lassos, blowguns and spear-throwers, as items. What one is like, rolling one, what it is called, weighs, takes up in a grid and asks of its user. Shooting rules come in PR 4.

## Files

- `crates/shared/src/ranged/mod.rs`: the module list and re-exports, `designs`, `main_materials`. Tests in `tests.rs`. In `ranged/`:
  - `family.rs`: `Family` (11) and the kind of item each is. `design.rs`: `Design`, every weapon by name, its family and generic. `parts.rs`: `Construction`, `Profile`, `Spanning` (a class's draw and how much it eases Strength).
  - `table.rs`: `Row` (what a design may be like), `Cells`, `BASE`, `rows()` in roll order, `row(design)`. The rows are in `table/` by group, in that order: `bows.rs`, `crossbows.rs`, `thrown.rs` (slings, darts, clubs, boomerang), `entangling.rs` (bolas, net, lassos), `tubes.rs` (blowguns, spear-throwers). Changing the order changes rolls.
  - `form.rs`: `RangedForm`, its `name`, `hands`, `construction`, `shape`, `grams`, `grams_at`, `draw_at`. `roll.rs`: `roll_ranged`, `roll_design`. `strength.rs`: `strength_asked`. `skill.rs`: `skill_path`, `skill`, `thrown_blade`.

## Public API

- `roll_ranged(rng, family, size, material) -> Option<RangedForm>`: a design of the family by weight (only those whose main part may be `material`, if asked), then `roll_design(rng, design, size, material)`. `None` when nothing is made of that material. Items normally get these through `item_form` (`give_form_to`, `ItemForm::Ranged`).
- `RangedForm { design, length, draw, main, second, profile, spanning, count, generic_only }`: length in mm, draw in kgf (bows and crossbows only), main and second parts' materials (`Row::mains`, `Row::seconds` say which parts), a bow's profile, a crossbow's spanning, bolas' weights. `name()`, `family()`, `hands()`, `construction()`, `shape()`, `grams()`, `grams_at(size)`, `draw_at(size)`, `strength_asked(size)`, `skill_path()`, `skill()`.
- `Family::ALL`, `Family::kind`, `Family::draws`; `Design::name`, `family`, `generic`, `is_generic`; `designs()`; `main_materials(family)` (Give Item's choices); `Construction::of(material)`, `Profile`, `Spanning::draw`, `Spanning::advantage`; `STRENGTH_METAL_PERCENT`.
- `thrown_blade(&BladeForm) -> Option<&str>`: the thrown skill a blade made to be thrown goes under (javelins, pila, angons, harpoons, assegais, throwing knives and axes, franciscas, tomahawks).

## Depends on

- `shared::rng`, `shared::item` (`Shape`, `ItemKind`), `shared::material`, `shared::creature` (`Size`), `shared::blade` (`BladeForm`, for `thrown_blade`), `shared::skill`, `serde`.

## Used by

- `item` (`ItemKind::ranged_family`, `ranged_def.rs`), `item_form` (`ItemForm::Ranged`, Give Item's material), `wear` (two-handed ones take both hands), `requirement` (Strength), `value` (the main material); client `item_popup` (`ranged.rs`: draw, spanning, two-handed).

## Notes

- Unlike blades, a form keeps its design, so its name never changes; a form made at another size than ordinary by a roll is called by its design's generic name ("Giant Longbow", never "Giant English Longbow"), as blades are.
- A design's row bounds its length and draw and lists its materials, profiles and spanning classes by weight: those are its size grid. Rolling: length, main material (still rolled when asked, so asking leaves the rest of the rolls as they were), second, profile, spanning, draw, count, in that order.
- Draw from make: within the row's span (or its spanning class's, for a crossbow whose row sets none), half by where its length falls, half by chance. Bows' weight from limb cross-section for the draw (self and laminated thickest, composite thinner, metal thinnest) times length and density, plus string and grip; crossbows' from a stock and a prod; the rest along the row's weights by length, scaled by the main material against the row's first (bolas by their weights).
- Strength asked: 60 + ⁴⁄₃ a kgf of draw at its size (30 kgf asks the median 100), metal bows ×1.5, crossbows' draw first divided by their spanning's advantage (a windlass 8). First guesses. Others ask nothing.
- Construction follows from the limbs' material: wood self (bamboo laminated), horn composite, metal metal.
- Cells: a cell for each 25 cm (bows, clubs), 20 cm (crossbows, 2 wide; darts, 30 cm for a yumi), as wide as long for a chakram, fixed for slings, shuriken, bolas, nets, lassos and the boomerang's L. At most 8 long.
- Javelins, throwing knives and throwing axes are blades (`shared::blade`), held and swung as any; the Angon was added to blade's spears for this plan.
- Where it all came from: `docs/context/research-ranged-weapons.md`.
