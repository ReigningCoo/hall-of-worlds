# shared: shield

Shields as items (shields plan PR 1, `docs/context/shields.md`): bucklers, round shields, kite and heater shields and body shields, every one held in one hand (owner, 2026-12-01). What one is like, rolling one, what it is called, weighs, takes up in a grid, the Strength it asks and how much of a body it covers. Blocking by facing is `shared::combat`'s (`block.rs`, PR 3), stopping shots too (`shot_block.rs`, PR 4). Slinging on the back (PR 6) is here (`sling.rs`) and in `shared::wear` (`WearAt`). Not the Defend ability (PR 5, `combat`'s), bashing (PR 7), placing (PR 8) or mobs' shields (PR 9). Research: `docs/context/research-shields.md`.

## Files

- `crates/shared/src/shield/mod.rs`: the module list, re-exports, `designs`, `rolled_designs`. Tests in `tests.rs`. In `shield/`:
  - `family.rs`: `Family` (Buckler, Round, Kite, Tower), its Defence leaf (`leaf_key`, `skill`).
  - `outline.rs`: `Outline` (21 face shapes), how much of its box the face fills (`fill`), its edge's length (`edge`), a curved face's extra (`curve`).
  - `grid.rs`: `Grid` (outline, family, heights, `Width`), `GRIDS` (the research's grids), `grid_of`, `STEP_CM`; `Width::{Same, Share, Cm}` and `Width::at` (the widths at a height, in 5 cm steps, never empty).
  - `construction.rs`: `Construction` (planks, laminated, carved, wicker, rattan, rawhide on a staff, layered hide, leather over wood, metal over wood, metal, sheet metal): thickness of its main material, tallest made (`most_cm`: metal 65 cm), what its main part, facing and rim may be (`mains`, `takes`, `facings`, `rims`), whether it takes a spiked boss.
  - `parts.rs`: `Facing`, `Rim`, `Boss`, `Grip` (only shown), `Profile`, `Extra` and the set `Extras`, each part's grams.
  - `paint.rs`: `Pattern`, `Paint` (a pattern in the two tinctures of a `Heraldry`, the charge only for `Arms`; `armour::shoulders::Heraldry` shared).
  - `design.rs`: `Design` (45 named designs, saved by name), `name`, `family`, `generic`.
  - `table.rs`: `Row` (what a design may be like), pattern lists, `BASE`, `rows()` in roll order, `row`. The rows are in `table/`, one file a family (`bucklers.rs`, `rounds.rs`, `kites.rs`, `towers.rs`): changing the order changes rolls.
  - `form.rs`: `ShieldForm`, `family`, `outline`, `name`, `shape` (a cell a 25 cm). `weight.rs`: `face_cm2`, `grams`, `grams_at`. `strength.rs`: `strength_asked`. `cover.rs`: `cover`, `cover_of`, `MOST_COVER`. `hollow.rs`: `ShieldForm::hollow`, `HOLLOW_TAKES`, `HOLLOW_CELLS` (PR 4; tests in `hollow_tests.rs`). `bash.rs`: `ShieldForm::bash_split` (PR 7: blunt, stab added by a spiked boss `SPIKED_BOSS_STAB` and spikes, a point, prongs or horns `EXTRA_STAB` each, at most `MOST_BASH_STAB`).
  - `roll.rs`: `roll_any_shield`, `roll_shield`, `roll_design`, `main_materials`.
  - `sling.rs` (PR 6): `Family::slings`, `ShieldForm::slings`, `slung_cover`, `by_cover`, `SLUNG_MOVE_PERCENT`, `SLUNG_AGILITY_PERCENT`, `SLUNG_FRONT_LOSS`, `SLUNG_SHARE`.

## Public API

- `roll_any_shield(rng, size, material)` (a family by weight first: Round 40, Kite 25, Buckler 20, Tower 15), `roll_shield(rng, family, size, material)`, `roll_design(rng, design, size, material) -> Option<ShieldForm>`: `None` only when nothing is made of the material asked. Give Item and shops through `item_form` (`ItemKind::Shield` → `ItemForm::Shield`); `main_materials()` are Give Item's choices.
- `ShieldForm { design, height, width, construction, main, facing, rim, boss, grip, guige, profile, extras, darts, paint, generic_only }`: sizes in whole cm at an ordinary person's scale, `darts` the hollow's (Clipeus 5). `family()`, `outline()`, `name()` (generic when made at another size), `shape()`, `face_cm2()`, `grams()`, `grams_at(size)`, `strength_asked(size)` (40 + 15 a kg, through `requirement::item_requirements`), `cover(size, &Frame)` (face against the bearer's height × width across the arms, per mille, at most `MOST_COVER` 950); `cover_of(face_cm2, size, frame)` the same from a face's area, for `combat::HeldShield` (PR 4: shots stopped, `combat`'s `shot_block.rs`). `hollow()`: with `darts`, its own grid (`ContainerDef`, `HOLLOW_CELLS` 1 × 3, throwing darts only, at most `darts`), so `Item::container()` gives it one: darts go in and out as in any grid, and Ranged Attack throws from it with no dart in hand (`ranged::held`).
- `Family::{ALL, name, leaf_key, skill}`, `Design::{name, family, generic}`, `designs()`, `rolled_designs()`, `Outline`, `Grid`, `GRIDS`, `grid_of`, `Width`, `STEP_CM`, `Construction`, `Facing`, `Rim`, `Boss`, `Grip`, `Profile`, `Extra`, `Extras`, `Paint`, `Pattern`.

## Depends on

- `shared::rng`, `shared::material`, `shared::item` (`Shape`, `MAX_SHAPE_SIDE`), `shared::creature` (`Size`), `shared::body` (`Frame`), `shared::skill` (`SkillId`), `shared::armour::shoulders` (`Heraldry`), `serde`.

## Used by

- `item` (`ItemKind::Shield`, Armour, `def.rs`), `item_form` (`ItemForm::Shield`, `give_to.rs`, `choices.rs`, `measure.rs`, Material its only field), `combat` (`HeldShield`, `Wielded::shield`), `wear` (one shield held: `check.rs`), `requirement` (Strength), `value` (the face's main material), `shop` (armoursmiths), `bonus` (no armour bonuses for a shield).

## Notes

- Slung on the back (PR 6, owner 2026-12-01): `ShieldForm::slung` says a worn shield is on the back (set by `wear::WearAt::set_on`, never rolled, cleared by `Item::taken_off`); only Round, Kite and Tower ones (`slings`). It is worn at Over on the Back (`Item::worn_locations`, `worn_layer`), over a pack or cloak without covering them, one at a time, beside a held shield or a two-handed weapon. Its costs go by `slung_cover`, its face against an ordinary person at its own scale, so the same shield costs the same to anyone it fits: `by_cover(face, most)` scales `most` from 0 to all at `MOST_COVER`. Moves (`Stat::MoveCost`, up to 20%) and Agility (up to −15%) are its worn bonuses (`bonus::item_bonuses`); front Defence (up to −20%) and its rear defence (half its leaf, `SLUNG_SHARE`; shots by its whole face) are `combat`'s. First guesses, all.

- Rolling: a row of the family by weight, then a height among the row's 5 cm steps that some construction can be made at (and of the material asked), a width among `Width::at`, then construction, main, facing, rim, boss, grip, guige, profile and paint in that order. A row's own lists only pick among what its construction allows (else the construction's own), and a spiked boss becomes domed on rattan or hide. The research's never-made list holds by the rows and these rules (tested): no metal over 65 cm, no boss on kites, heaters or pavises, the Argive grip only on dished round shields of 80 cm or more.
- Weights: face area (× 1.15 curved) × (thickness × density + facing), rim along the edge, then boss (smaller under 60 cm across), grip, guige and extras. `weights_match_the_museum_pieces` keeps the targe, rotella, dhal, buckler, targhetta, pavise, hand pavise and a 50 cm adarga within 25% of museum figures; the ignored `print_weights` lists every design's.
- Every design's family is its Defence leaf; generic names: Buckler, Round Shield, Oval Shield, Kite Shield, Heater Shield, Tower Shield, Pavise (the Madu stays a Madu). The Tower Shield row is only a name.
- Shields are Armour in the categories (sold by armoursmiths, practising Defence when held), but a held shield gets none of armour's bonuses by the kg (`bonus::item_bonuses`) nor guards a place (`protection::pieces`): it blocks instead (PR 3).
- Pictures and models are `client: item_art`'s (`shield/`, PR 2), and its wiki pages `xtask wiki`'s (`shield_*.rs`, `docs/shields/`).
