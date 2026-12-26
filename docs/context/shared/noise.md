# shared: noise

Noise (mob behaviour plan PR 6): a sound at a place with a loudness, muffled by walls, closed doors and fog between, heard by a listener's hearing and distance with a hashed roll. Both sides use it: the server for mobs hearing, the client for the sneaking eye. Not what mobs do about a noise (the server's `entities`).

## Files

- `crates/shared/src/noise.rs`: `Source` (Footsteps, Blow, Spell, Door, DoorKicked, Call, Shot (loosing, 4 cells), Impact (a shot striking, 6), Trap (an alarm trap's bell, 16; traps plan PR 2), Coins (something taken from a heap of coins, 4, less sneaking: `Noise::coins`; dragons plan PR 4), Work (felling, splitting, hammering begun, 8; new sources go last, as `roll` hashes their number); `cells`: how far each carries for normal hearing in the open), `Noise { source, at, loudness }` (loudness in units, 240 a cell; `new`, `blow` by a weapon's `Loudness`, `footsteps`, `call` by an `behaviour::Alarm`'s cells).
- `noise/loudness.rs`: `Loudness` (Silent, Quiet, Ordinary, Loud: how loud a weapon's blows are, blunt weapons plan PR 7; `combat::Weapon::loudness`, `blunt::Loudness` re-exports it), `blow_cells` (1, 4, 8, 16).
- `noise/footsteps.rs`: `Footsteps { sneaking, searching, skill, armour_grams }` (`of(sneaking, searching, skills, worn)`, `loudness`): `WALK_CELLS` 5, +1 cell a `ARMOUR_GRAMS_PER_CELL` (5 kg), sneaking × `SNEAK_WORST_PER_MILLE` (½) at 0% Sneaking to `SNEAK_BEST_PER_MILLE` (⅛) at 100%, searching (`ability::Ability::Search`) × `SEARCH_PER_MILLE` (1¼, never Sneak's quiet); `on_snow` (`in_snow`, an outside cell under lying snow: `dungeon::Level::snow_at`; fog plan PR 3) × `SNOW_STEP_PER_MILLE` (½), footsteps only.
- `noise/muffle.rs`: `muffled(level, from, to, loudness)`: each wall cell crossed leaves `WALL_PER_MILLE` (⅓), each closed door `DOOR_PER_MILLE` (½), and the fog of the cells crossed, added up, `fog::muffle`'s share (a full 255 about a wall; fog plan PR 2); the end cells never count.
- `noise/hear.rs`: `hearing_per_mille` (None 0, Poor ½, Normal 1, Keen 1¾: a blow's 4, 8, 14 cells), `Hearer { at, hearing, seed }` (seed from the listener's `Id::seed`), `reach`, `chance` (per mille: certain within half the reach, down to nothing at its end), `heard_share` (per mille: how loud it is where the hearer stands, full beside it falling evenly to nothing at the reach, 0 beyond; no roll, so the same every time; sound effects plan PR 2, for playing and drawing what is heard, never for whether a mob hears), `roll` (0 to 999, a hash of the seed, tick, place and source), `heard`.

## Public API

- Everything above.

## Depends on

- `creature::Acuity`, `dungeon::Level`, `fog::muffle`, `spot`, `rng::Seed`, `bonus::armour_grams`, `movement::MOVEMENT_SKILLS`, `skill::Skills`, `item::Item`.

## Used by

- `combat`: `Weapon::loudness`; `blunt`: `BluntForm::loudness`; `trap`: `alarm_noise`.
- server: `entities/noise.rs` (mobs hearing, wind-ups by `Act::noise`), `run_mobs` (footsteps), doors, casting and shooting (`make_noise`), `entities/curious.rs` (alarm calls, `Noise::call`).
- `sound` (`best_share`: the loudest a player, their companions and group members hear a noise).
- server: `entities/heard.rs` (what players hear but can't see).
- client: `sneak_eye` (how noticeable the player is), `sfx` (through `shared::sound`).

## Notes

- Numbers are Claude's first guesses, to check in play.
- Footsteps are one noise a cell stepped into, so the roll comes once a step; someone searching standing still makes one a second (the server's `run_mobs`).
