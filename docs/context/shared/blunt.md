# shared: blunt

Blunt and flexible weapons (blunt weapons plan PR 1, `docs/context/blunt-weapons.md`): clubs, maces, hammers (with the blunt polearms and hammers as tools), flails, chain and cord weapons, staves, short sticks, whips and knuckledusters, as items. What one is like, rolling one, what it is called, weighs, takes up in a grid, how loud it is and how its harm divides. Only fully blunt weapons (and whips) are here: a rigid head cutting more than 10% is a blade (`shared::blade`). Combat takes them up through `combat::Weapon::of` and `Split::of_blunt` (PR 2: `combat.md`); throwing (PR 4, built: `ranged::thrown_blunt`, `Launcher::Blunt`), models (PR 5, built: `client: item_art`'s `blunt.rs`), shops and mobs (PR 6, built: `shop::give_stock_form`, `mob/gear.rs`, `item_form::give_blunt_within`), noise (PR 7, built: `noise::Noise::blow`), ensnaring (PR 8) and hidden parts in play (PR 9) come later.

## Files

- `crates/shared/src/blunt/mod.rs`: the module list and re-exports. Tests in `tests.rs`. In `blunt/`:
  - `family.rs`: `Family` (9), the kind of item each is, `others` (smaller families first, `BY_SIZE`). `parts.rs`: the property enums. `fittings.rs`: `Fitting`, `Fittings` (a set, with each one's grams).
  - `cells.rs`: the size grid (`CELLS`, by `Build`, a generic name each), `carried` (the length that decides cells: a side head adds nothing, a joined head folds back, a cord or lash is coiled).
  - `form.rs`: `BluntForm`, its `name`, `is_tool`, `two_handed`, `shape`, `loudness`. `weight.rs`: `grams`, `grams_at`. `split.rs`: `Shares`, `BluntForm::shares`, `MOST_RIGID_CUT`.
  - `table.rs`: `Row` (what a name asks for), `fits`, `specifics`, `heads_of`, and `rows()` in roll order. The rows are in `table/`, one file per family (`clubs.rs` … `fists.rs`), with `templates.rs` (a blank row and one per build, hands, materials by how often): changing the order changes rolls and which of two equal names wins.
  - `properties.rs`: `roll_properties`, everything rolled from a row in a fixed order (reordering changes every weapon), skipping parts that don't apply to the build or head. `within.rs`: one row within limits. `roll.rs`: `roll_blunt`, `roll_blunt_at`, `roll_blunt_at_within`, `roll_blunt_within`, `commission_blunt`, `Rolled`. `names.rs`: `weapon_names`, `head_materials`.

## Public API

- `roll_blunt(rng, family, quality)`, `roll_blunt_at(.., size)`, `roll_blunt_at_within(.., size, limits) -> Option<BluntForm>`, `roll_blunt_within(.., limits) -> Option<Rolled>`, `commission_blunt(rng, name, quality, size, limits)`: as blades' (`blade.md`), `Limits::metal` being the head's material. Items get these through `item_form` (`ItemForm::Blunt`, Give Item's material and limits, `give_commission` after blades).
- `BluntForm { family, build, head, handle, girth, thickness, head_kind, face, flanges, spikes, top, back, section, taper, join, sections, tails, hands, fittings, hidden, head_material, haft_material, decoration, generic_only }`: lengths in mm at an ordinary person's scale (what `head` and `handle` measure goes by the build: a lash's length, a cord's, the knuckle bar's width), `girth` the head's cross-section in mm² and `thickness` the haft's or cord's in mm, by which it weighs. `name()`, `is_tool()` (its name's row is a work tool's), `two_handed()`, `shape()`, `grams()`, `grams_at(size)`, `loudness()` (`Loudness`, `noise::Loudness` re-exported, given to `combat::Weapon::loudness` for the blow's noise (PR 7): whips Loud, saps and rope cords Silent, wood, bone and leather Quiet, metal Ordinary), `shares()` (`Shares { cut, stab, blunt }` in thousandths, from the head's parts; a hidden part counts nothing).
- `Family::{ALL, kind}`, `Build`, `Head`, `Face`, `Top`, `Back`, `Section`, `Taper`, `Join`, `Hidden`, `Decoration`, `Loudness`, `Fitting`, `Fittings::{NONE, has, with, iter}`, `MOST_RIGID_CUT` (100).
- `weapon_names(family)`: its rows' names, then the generic names of cells they reach (the skill tree's leaves, `skill::Filled::BluntWeapons`). `tool_names(family)`: its work tools' row names (what a blacksmith stocks, `shop::give_stock_form`). `head_materials(family)`: what its heads may be made of (Give Item's choices).

## Depends on

- `shared::rng`, `shared::item` (`ItemKind`, `Shape`, `Quality`), `shared::item_form` (`Limits`), `shared::material`, `shared::creature` (`Size`), `shared::blade` (`Hands`), `serde`.

## Used by

- `item` (`ItemKind::blunt_family`, `blunt_def.rs`), `item_form` (`ItemForm::Blunt`, `give_weapon.rs`, `choices`, `fields`), `combat` (`Weapon::of_blunt`, `Split::of_blunt`, `WeaponType`), `skill` (`weapon_names`), `wear` (`two_handed`), `coating` (`shares` by `Split::of_blunt`), `value` (the head's material), `ranged` (`thrown_blunt`, `Launcher::Blunt`, `line_units`), `shop` (`tool_names`, `BluntForm::is_tool`), `item/saved_club.rs` (`give_commission`); `wear` (`ItemForm::drawn_held`, `as_seen`: held ones shown to others without their hidden part); client `item_art` (models, PR 5: `blunt.rs`).

## Notes

- Rolling: a row of the family by weight, then a part of a cell its lengths reach, then each property in order within what the row allows, then the head's length (a stick's own length) cut by weight. Only cells listed in `CELLS` are made, so nothing is rolled and thrown away. Rows that can't keep to limits are passed over; one too heavy tries its lightest materials first.
- `name` looks at the form alone, within its family: the row asking for the most things wins, then the earlier in the table, else the cell's generic name. A row's head materials count too (a wooden maul isn't a Sledgehammer) but not towards how specific it is. `is_tool` goes by the name, so a Maul rolled with a flat steel face and nothing behind is a Sledgehammer, and a tool.
- One piece (a stick, a club with no head materials of its own) is all its haft's material; on the hand there is no haft.
- Weights: head length × girth × the head material's density (× tails on joins, cords and lashes), the haft as a cylinder, plus fixed grams for spikes, tops, backs, joins and fittings. First guesses calibrated to museum pieces; `weights_match_the_museum_pieces` keeps a few in range, and the ignored `print_weights` lists every name's.
- Shares (the research's proposed splits): rigid heads never over `MOST_RIGID_CUT`; lashes may cut (one tail 400, rawhide 300, many or barbed tails 600). Spikes add 200 stab (250 on a weight), a top spike 100 or 200, a beak, spike or pick behind 400 (a quarter of that behind a pick), at most 900 in all.
- Tools (hammer, mallet, sledgehammer, pickaxe, splitting maul, crowbar, shovel, threshing flail) are rows of the family they fight like; the shovel is a Staff row with a head on top. Hidden parts: the makila's spike and the jitte's blade always, the walking stick's blade and the chigiriki's chain sometimes.
- The knobkerrie, rungu, waddy, throwing club and aklys are thrown too (Ranged Attack, `ranged::thrown_blunt`), the aklys and rope dart on their cords, pulled back (`ranged::line_units`); they were `shared::ranged` designs until PR 4, and saved ones load as these rows (`item/saved_club.rs`). The gunstock war club's, sagaris's and vajra-mushti's bladed forms, the macuahuitl and the kusarigama are blade rows; the gunstock war club and sagaris share their names with their blunt rows (`give_commission` finds the blade first).
- Where it all came from: `docs/context/research-blunt-weapons.md`.
