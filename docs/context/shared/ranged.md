# shared: ranged

Ranged weapons shot or thrown by muscle alone (ranged weapons plan PR 1, `docs/context/ranged-weapons.md`): bows, crossbows, slings and staff slings, darts, throwing clubs, boomerangs, bolas, throwing nets, lassos, blowguns and spear-throwers, as items. What one is like, rolling one, what it is called, weighs, takes up in a grid and asks of its user; their ammunition, what each shoots, where a shot comes from and how long reloading takes (PR 2). Shooting rules come in PR 4.

## Files

- `crates/shared/src/ranged/mod.rs`: the module list and re-exports, `designs`, `main_materials`. Tests in `tests.rs`. In `ranged/`:
  - `family.rs`: `Family` (11) and the kind of item each is. `design.rs`: `Design`, every weapon by name, its family and generic. `parts.rs`: `Construction`, `Profile`, `Spanning` (a class's draw and how much it eases Strength).
  - `table.rs`: `Row` (what a design may be like), `Cells`, `BASE`, `rows()` in roll order, `row(design)`. The rows are in `table/` by group, in that order: `bows.rs`, `crossbows.rs`, `thrown.rs` (slings, darts, clubs, boomerang), `entangling.rs` (bolas, net, lassos), `tubes.rs` (blowguns, spear-throwers). Changing the order changes rolls.
  - `form.rs`: `RangedForm`, its `name`, `hands`, `construction`, `shape`, `grams`, `grams_at`, `draw_at`. `roll.rs`: `roll_ranged`, `roll_design`. `strength.rs`: `strength_asked`. `skill.rs`: `skill_path`, `skill`, `thrown_blade`.
  - Ammunition (PR 2): `ammo.rs`: `Ammo` (8: arrows, bolts, sling stones, clay shot, lead bullets, blowgun darts, clay pellets, spear-thrower darts), its kind of item, cells, grams, damaged word, `bundle`, `SHEAF` (24). `head.rs`: `Head` (8 arrow heads; bolts four of them). `ammo_form.rs`: `AmmoMake`, `AmmoForm`, `roll_ammo`, `shafts`, `Item::ammo`, the damaged percentages. `takes.rs`: `Family::ammo`, `RangedForm::ammo`, `RangedForm::takes`, `AmmoFrom`, `ammo_to_use`. `reload.rs`: `fetch_ms`, `span_ms`, `reload_ms`, `tied_tools`, `SPANNING_TOOLS`, `Spanning::tool`, `Spanning::of_tool`. Tests in `ammo_tests.rs` and `reload_tests.rs`.

## Public API

- `roll_ranged(rng, family, size, material) -> Option<RangedForm>`: a design of the family by weight (only those whose main part may be `material`, if asked), then `roll_design(rng, design, size, material)`. `None` when nothing is made of that material. Items normally get these through `item_form` (`give_form_to`, `ItemForm::Ranged`).
- `RangedForm` (Hash, for pictures' looks) `{ design, length, draw, main, second, profile, spanning, count, generic_only }`: length in mm, draw in kgf (bows and crossbows only), main and second parts' materials (`Row::mains`, `Row::seconds` say which parts), a bow's profile, a crossbow's spanning, bolas' weights. `name()`, `family()`, `hands()`, `construction()`, `shape()`, `grams()`, `grams_at(size)`, `draw_at(size)`, `strength_asked(size)`, `skill_path()`, `skill()`.
- `Family::ALL`, `Family::kind`, `Family::draws`; `Design::name`, `family`, `generic`, `is_generic`; `designs()`; `main_materials(family)` (Give Item's choices); `Construction::of(material)`, `Profile`, `Spanning::draw`, `Spanning::advantage`; `STRENGTH_METAL_PERCENT`.
- `thrown_blade(&BladeForm) -> Option<&str>`: the thrown skill a blade made to be thrown goes under (javelins, pila, angons, harpoons, assegais, throwing knives and axes, franciscas, tomahawks).
- `Ammo` (`ALL`, `kind`, `of_kind`, `name`, `damaged_word`, `has_head`, `has_shaft`, `shape`, `grams`, `bundle`), `Head` (`of(ammo)`, `name`, `extra_grams`), `SHEAF`.
- `AmmoMake { ammo, head, damaged }` (`name`, `every(ammo)`: Give Item's choices, whole first), `AmmoForm { make, shaft }` (`name`, `shape`, `grams`, `material`, `accuracy_percent`, `harm_percent`, `damage()`: the broken or deformed one, for PR 4), `DAMAGED_ACCURACY_PERCENT` (40), `DAMAGED_HARM_PERCENT` (50); `roll_ammo(rng, kind, make, shaft)`; `shafts(ammo)`; `Item::ammo()`.
- `Family::ammo()`, `RangedForm::ammo()` (a bullet crossbow shoots shot and clay pellets), `RangedForm::takes(&Item)`; `ammo_to_use(&Inventory, &RangedForm) -> Option<(Id, AmmoFrom)>`: a tied holder's stack first (`Belt`), else the own grid or a bag's (`Pack`), whole before damaged, then the smallest.
- `fetch_ms(family, from)` (the belt's 1 to 2 s, the pack's `PACK_TIMES` 4 ×), `span_ms(spanning, draw, tools)`, `reload_ms(weapon, size, from, tools)`, `tied_tools(&Inventory)`, `SPANNING_TOOLS` (Belt Hook, Goat's Foot, Windlass, Cranequin with their classes and set-up times).

## Depends on

- `shared::rng`, `shared::item` (`Shape`, `ItemKind`, `Inventory`, `Item`), `shared::material`, `shared::creature` (`Size`), `shared::blade` (`BladeForm`, for `thrown_blade`), `shared::skill`, `serde`.

## Used by

- `item` (`ItemKind::ranged_family`, `ranged_def.rs`, `ammo_def.rs`: ammunition, holders and tools as kinds), `item_form` (`ItemForm::Ranged`, Give Item's material), `wear` (two-handed ones take both hands), `requirement` (Strength), `value` (the main material; ammunition's shaft or lead, stones and clay as raw goods, damaged ones a quarter); server `sites/trade.rs` (shops' ammunition by `Ammo::bundle`); client `item_popup` (`ranged.rs`: draw, spanning, two-handed; what shoots ammunition, damaged; spanning tools), `debug_menu` (Give Item's `Field::Ammo`), `item_art` (`ranged.rs`, `ranged/`: models of every family, ammunition, holders and tools; `held.rs`: held on creature models; PR 3); xtask `wiki` (`ranged_*.rs`: `docs/ranged-weapons/`).

## Notes

- Unlike blades, a form keeps its design, so its name never changes; a form made at another size than ordinary by a roll is called by its design's generic name ("Giant Longbow", never "Giant English Longbow"), as blades are.
- A design's row bounds its length and draw and lists its materials, profiles and spanning classes by weight: those are its size grid. Rolling: length, main material (still rolled when asked, so asking leaves the rest of the rolls as they were), second, profile, spanning, draw, count, in that order.
- Draw from make: within the row's span (or its spanning class's, for a crossbow whose row sets none), half by where its length falls, half by chance. Bows' weight from limb cross-section for the draw (self and laminated thickest, composite thinner, metal thinnest) times length and density, plus string and grip; crossbows' from a stock and a prod; the rest along the row's weights by length, scaled by the main material against the row's first (bolas by their weights).
- Strength asked: 60 + ⁴⁄₃ a kgf of draw at its size (30 kgf asks the median 100), metal bows ×1.5, crossbows' draw first divided by their spanning's advantage (a windlass 8). First guesses. Others ask nothing.
- Construction follows from the limbs' material: wood self (bamboo laminated), horn composite, metal metal.
- Cells: a cell for each 25 cm (bows, clubs), 20 cm (crossbows, 2 wide; darts, 30 cm for a yumi), as wide as long for a chakram, fixed for slings, shuriken, bolas, nets, lassos and the boomerang's L. At most 8 long.
- Javelins, throwing knives and throwing axes are blades (`shared::blade`), held and swung as any; the Angon was added to blade's spears for this plan.
- Ammunition (owner, 2026-11-29/30): counted, stacking by kind and form (make, shaft, quality); a sheaf is 24, which shops sell as one stack. Stones, clay shot and lead bullets are one kind, Sling Shot, told apart by form. Damaged: arrows, bolts and darts break (half their weight, a cell or so shorter), lead bullets deform; stones never do, and clay shatters to nothing (PR 4). Still shot, at 40% accuracy and 50% harm (first guesses). No recasting yet.
- Holders (`ItemDef::holding`): the Quiver takes arrows (2.4 kg, about 34), the Bolt Case bolts (3.5 kg, about 50), the Shot Pouch shot, blowgun darts and clay pellets (2.5 kg); spear-thrower darts have none. Fixed grids (4 × 3, 4 × 2, 4 × 2), not growing, limited by weight.
- Reloading (first guesses, tuned in PR 4): fetching from the belt 1 s (bows, blowguns), 1.5 s (crossbows), 2 s (slings, spear-throwers), four times that from the pack. Spanning: set-up plus draw² ÷ (3 × advantage) ms; by hand set-up 4 s, advantage 1; each tied tool its own set-up (belt hook 4 s, goat's foot 4.5, windlass 20, cranequin 15) and its class's advantage; the quickest is used, so a tool never slows anyone and none is needed (an arbalest is 28 to 43 s by hand, about 22 to 25 with a windlass). A tool works on any crossbow, whatever its class. A repeating crossbow's lever is 1.5 s.
- Where it all came from: `docs/context/research-ranged-weapons.md`.
