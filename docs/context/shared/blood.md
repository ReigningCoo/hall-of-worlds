# shared: blood

Blood on the ground (combat feedback plan PR 4): spots left under whoever a sharp blow (cut or stab) harms, how long they last and how they merge. The server keeps them per level in memory and decides; the client only draws them. Not saved anywhere.

## Files

- `crates/shared/src/blood.rs`: module docs and re-exports. Tests in `blood/tests.rs`.
- `crates/shared/src/blood/spot.rs`: `BloodSpot { at: Spot, size, made, lasts }` (radius in units, action ticks); `from_harm` (a minute a point of harm, `TICKS_PER_POINT`, at most `MOST_LASTS` 30 minutes; 20 units across for a point, its area by the harm, up to `MOST_RADIUS` half a cell), `left`, `faded`, `near` (middles closer than `MERGE_UNITS`, 20), `merge` (stays put; time left added up to the cap; areas added up to the most); `bleeds(DamageType)`: cuts and stabs.
- `crates/shared/src/blood/pool.rs`: `Blood`, a level's spots: `spill(at, harm, now)` merging into the nearest very near spot or adding one (at most `MOST_SPOTS`, 512, the soonest gone dropped), `age(now)` forgetting faded ones, `spots`, `is_empty`.

## Public API

- `Blood::spill(at, harm, now)`: the one call for anything that spills blood (blows; Bleeding's ticks, PR 5, through the server's `BloodPools::spill`).
- `BloodSpot` (sent whole in `ServerMessage::Blood`), `bleeds`, the constants above.

## Depends on

- `combat` (`DamageType`), `spot` (`Spot`), `vitals` (`Points`), `energy` (`ACTION_TICKS_PER_SECOND`).

## Used by

- server: `blood` (`BloodPools` per level, spilled from `entities/harmed.rs` and `connections/combat/struck.rs`, told by `blood::sync`).
- client: `dungeon_map`'s `blood/` draws them.
- `protocol`: `ServerMessage::Blood`.

## Notes

- Times are the server's action ticks, so the client fades spots by `common::ServerTick` and both forget faded ones without a word.
- A merged spot keeps its place, so its look (hashed from where it lies) never jumps.
