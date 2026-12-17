# shared: search

Searching (`ability::Ability::Search`, a toggle every creature knows; hidden pois plan PR 3): how far a searcher finds hidden pois on the world map, and the chance each second of finding a secret door within touching distance on a level, searching or not. Its pace is Sneak's on levels (`energy::sneak_move_energy`, used by the server and the client's `player` for either toggle) and twice as long a step on the world map (`movement::searching_step_time`); its footsteps are `noise`'s (`Footsteps::searching`, 125%). Sneak and Search turn each other off (the server's `toggle_sneak` / `toggle_search`).

## Files

- `crates/shared/src/search.rs`: everything below.

## Public API

- `SEARCH_REACH_SQUARED` (2 × `poi::FIND_DISTANCE`², about 11.3 points: double the area), `find_reach_squared(searching)` (the squared reach for `poi::within_squared`: 64 walking past, 128 searching).
- `DOOR_REACH` (1 cell either way of the player's cell), `SEARCHING_PER_MILLE` (50), `PASSIVE_PER_MILLE` (5), `MOST_PER_MILLE` (500), `door_chance_per_mille(searching, perception, observation)`: the base × Perception ÷ 100 × (1 + Observation ÷ 2 at full skill), capped.
- `finds_door(character, map, door, second, per_mille)`: a hash of `character.seed().derive("search")` over the map, the door's cell and the second, as `alcohol`'s stumbles.
- `SEARCH_PRACTICE` (17): Observation practised a second searching, through the server's 5-second windows.

## Depends on

- `poi::FIND_DISTANCE`, `movement::FULL`, `id::Id` (`seed`), `rng`.

## Used by

- `trap` (`find_per_mille`, `finds_trap`: traps found by the same chances and roll).
- server: `connections/messages/searching.rs` (`Client::keep_search`, once a second: doors through `sites::unfound_secret_doors` and `learn_secret_doors` (group mates told), traps through `sites::traps`' `Client::look_for_traps` (traps plan PR 5: "trap here", found without their kind), the world map through `sites::found_on_map`), `world_map::stepped` (the reach after a step). Pets doing Search and track (companions plan PR 9, the server's `companions/tricks.rs`) roll the same chances round themselves through `unfound_secret_doors_near` and `look_for_traps_near`.

## Notes

- Owner's numbers (2026-12-09): 5% a second searching, 0.5% not, at Perception 100; the Observation and Perception scaling and the cap are Claude's.
- Traps use the same once-a-second look (traps plan PR 5), through `trap::find_per_mille` and `finds_trap`.
