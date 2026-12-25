# shared: fog

Fog as a game rule (fog plan PR 2, `docs/context/design/worlds.md`): how thick fog is on a cell, and what it does to sight and hearing. Where fog lies is kept on `dungeon::Level` (`dungeon/fog.rs`); the weather's outdoor fog (PR 3) is worked out by `shared::weather`'s `outdoors` and set by the server; the Fog spell sets spell fog. Not how fog is drawn (client `dungeon_map`, PR 5).

## Files

- `crates/shared/src/fog.rs`: `FogDensity` (`u8`, 0 to 255), `STEAM` (255), `OPAQUE` (255: the fog a line of sight may cross, added up, before it stops; steam after one cell, mist of about 40 after six), `Through` (`Sight` thinned by fog, `Light` not), `FULL_FOG_PER_MILLE` (333: what a full `OPAQUE` of fog leaves of a noise's reach, as a wall), `muffle(reach, fog)` (whole `OPAQUE`s each leave `FULL_FOG_PER_MILLE`, a part of one a share).
- On the level (`dungeon/fog.rs`): `Level::fog_at` (the larger of the outdoor fog on outside cells and the spell fog there), `spell_fog_at`, `set_spell_fog`, `spell_fog()`, `outdoor_fog`, `set_outdoor_fog`; lying snow (PR 3): `snow_lies`, `set_snow_lies`, `snow_at` (outside cells only).

## Public API

- Everything above.

## Depends on

- Nothing.

## Used by

- `dungeon`: `clear_line` (so `line_is_clear`, `spots_are_clear` and `Sight`; `Sight::add_light` for light, `walls_are_clear` for what flies), `Level`'s fog.
- `noise`: `muffled` takes `muffle`'s share for the fog crossed.
- `protocol`: `SpellNews::Clouds`'s `density`.
- server: `sites/spell_marks.rs` (steam and the Fog spell as spell fog, each cloud kept with its own end, the thickest still there counting, also on mobs' copy of the level), `connections/cast/place.rs`, `sites/weather.rs` (outdoor fog and snow).
- `weather`: `Outdoors::fog`.
- client: `dungeon_map`'s `spell_fx/clouds.rs` (`fog_colour`), `mesh::reach` (light through `add_light`).

## Notes

- Steam blocks exactly as clouds of steam did: on any cell a line comes near (the end cells never). Thinner fog counts only on the cells a line passes through, 4 units inside their edges, so grazing a corner adds nothing.
- Light by the rules ignores fog; how fog dims light on screen is the radiance scene's (PR 6).
- The numbers (mist's 40, a full fog about a wall) are first guesses, to tune in play.
