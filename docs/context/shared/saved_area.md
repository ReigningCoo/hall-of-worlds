# shared: saved_area

Saved Areas (saved areas plan PR 1 of 4): static, hand-editable snapshots of a place, a site's levels or a square of wilderness, with what lies there and who is there, kept as RON files (`dev_areas/<name>.ron` in the repo, from PR 2) and loaded for dev runs like a Dev Area. This module is the format, checking it, and turning levels into it and back; saving, loading and capturing are the server's (PRs 2 and 3), menus the client's (PR 4).

## Files

- `crates/shared/src/saved_area.rs`: the module, `pub use`s. In `saved_area/`: `area.rs` (`SavedArea`, `SAVED_AREA_VERSION`, `DEFAULT_SQUARE`, `SQUARE_SIZES`, `is_good_name`), `crop.rs` (`SavedLevel::cropped`), `clear.rs` (`SavedLevel::clear_round`), `level.rs` (`SavedLevel`), `legend.rs` (the standard letters), `rooms.rs` (rooms as runs), `heights.rs` (corner heights as rows of numbers), `from_level.rs` (`SavedLevel::from_site_level`), `to_level.rs` (`site_level`, `relief`), `things.rs` (`SavedThings`, `TreeState`), `mobs.rs` (`AreaMob`), `check.rs` (`SavedArea::check`), `error.rs` (`AreaError`), `text.rs` (`to_ron`, `from_ron`).

## Public API

- `SavedArea { version, name, kind, source, seed, ruin, basement, levels }`: `kind` the `PoiKind` it is drawn and treated as (levels up for a building's, a cave's swell rules none: its heights are stored), `source` a note for people, `seed` what hashed looks (stairs' styles) come from, the site's own when captured. `new(name, kind)`, `is_good_name` (1 to 64 ASCII letters, digits, `-`, `_`), `to_ron()` (pretty, depth 4: levels' fields and rows a line each, anything deeper on one line), `from_ron(text)` (unchecked), `check() -> Vec<AreaError>`.
- `SavedLevel`: `bounds`, `legend` (letters added or changed over the standard ones), `cells` (rows of letters from the north), `rooms` (`{id: [(x, y, length)]}` runs east), `heights` (`height + 1` rows of `width + 1` numbers, units of 240 a cell; none when flat), `natural_walls`, `stairs`, `entrance`, `buildings`, `fields`, `walls`, `swings`, `locked`, `furniture` (floor pieces, then any standing on them, placed in order), `decor`, `herbs`, `fruit`, `vegetables`, `fungi` (every kept patch), `tree_kinds`, `felled`, `things`, `mobs`. Every field but `bounds` and `cells` defaults to empty, so a hand-written file can be tiny. `from_site_level(&SiteLevel, Option<&Relief>)`, `site_level(index) -> Result<SiteLevel, AreaError>` (exactly the level written down), `relief(index)`. `cropped(bounds, relief)` (PR 3: only what lies in `bounds`, within the level's own: cells, room runs cut, furniture and decor wholly inside, plants, trees, doors, stairs; buildings, fields and walls reaching in kept whole; heights from `relief`; no things or mobs), `clear_round(at)` (open ground under stairs at `at` and where trees or liquids are round it, walls and fences left, plants round it and furniture on it taken away).
- `DEFAULT_SQUARE` (64) and `SQUARE_SIZES` (16 to 256): a wilderness square's cells across when saved (`SavedAreaAsk::Save`'s `size`, 0 the default).
- `SavedThings`: the server's per-level state as its `LevelSave` keeps it, in shared types so the server copies it in and out: `ground` (bags by `Spot`), `doors`, `traps`, `benches`, `racks`, `bottle_racks`, `bars`, `fireplaces`, `stores`, `made_benches`, `campfires`, `plants_picked`, `trees` (`TreeState`, the server's `TreeSave`). `is_empty`.
- `AreaMob { spawn: mob::Spawn, spot, carried, gear }`: a mob as it would spawn (every `Spawn` field defaulted, so `(spawn: (kind: Wolf, position: (3, 4)))` will do), where it stood, and what of its record is kept. `spot()` (the middle of its cell if none).
- `cell_mark(Cell)`, `standard_cell(char)`: the standard letters, the debug API's `server.cells` ones but `*` for a garden (`"` would need escaping in RON). `cell_mark` is a match, so a new kind of cell won't compile until it has a letter.
- `AreaError { level, row, column, what }` (`Display`: "level 0, row 2, column 5: ..."; rows and columns from 1 in the text).
- Elsewhere: `site::Site::from_saved(Arc<SavedArea>)` (checked first: every fault on refusal), `Site::is_saved`, `Site::saved_relief(index)`; `relief::LevelGround::Saved(Relief)`.

## Depends on

- `dungeon` (`Level`, `Cell`, `RoomId`), `site` (`SiteLevel`, `Stairs`, `TownBuilding`, `FieldLook`, `WallLook`), `relief` (`Relief`), `mob` (`Spawn`), the kinds kept on levels and in things (`decor`, `door`, `furniture`, `herb`, `fruit`, `vegetable`, `fungus`, `tree`, `bar`, `bottle_rack`, `cask_rack`, `campfire`, `chest`, `crafting_bench`, `fireplace`, `trap`, `woodcutting`, `item`, `spot`), `ron`, `serde`.

## Used by

- `site` (`Site::from_saved`, `Plan::Saved`), `relief` (`LevelGround::of_site` gives a saved site's levels `Saved` or `Flat`). The server's `sites/saved_area/` (PR 2: captured from a site, loaded as `SiteId::Saved`; PR 3: a square of wilderness, `capture_wild.rs`), the client's `dev_tools` (`HOW_DEBUG_SAVED_AREA`) and `debug_menu` (Dev Area's Generator, Save Area: PR 4).

## Notes

- `check` finds: a bad name, no levels, rows of the wrong count or length, letters with no cell, heights that don't fit, room runs, stairs, the entrance or mobs off the level, stairs or the entrance on a cell no one can stand on, stairs to a level with no stairs back, and level 0 with no entrance and no stairs to the world map.
- Left out of a level, as transient: spell fog, the weather's fog and lying snow (the server sets them as it plays), and campfires on the level itself (kept in `things.campfires`, from which the server sets them). Also left out for now: town buildings' saves (shop stock, standing), corpses, scents, mobs' memories and unsettled doings.
- A saved site is never furnished or given cellar casks (`Site::level`): its furniture is all in the file. It has no `camp_fire`: a camp's fire is in its `things`.
- A square of wilderness (PR 3) is one level of kind `site::DEV_AREA_KIND`, in the cells of the player's frame as they were (not moved to 0), so looks hashed by cell (trees, plants) match the live wilderness; its heights are stored, its only stairs lead up to the world map where the player stood, and its town buildings have a set quality and trades (the site's own aren't in the wilderness window).
- Every generator kind's levels (and a ruined castle, the Tavern) round-trip exactly, alone and through RON (tests).
