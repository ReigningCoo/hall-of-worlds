# shared: swim

Swimming mobs (bestiary PR 19): which kinds live only in the water and what that changes for blows. Their movement is `clearance`'s `Footing::Aquatic` and `movement`'s `*_by` functions; the server's `entities/notice/swim.rs` gives mobs' bodies for reaching; the client draws fins (`item_art`'s `fins.rs`) and swims them (`animation`'s `gait/swim.rs`).

## Files

- `crates/shared/src/swim.rs`: `swims`, `in_water`. Tests in `swim/tests.rs` (swimmers standing only in water, staying in it, never jumping out or over land, walkers never entering deep water, routes and room maps keeping to the water, bites only on those in the water, only fish, eels and sharks swimming, the fish layout and its hit places).

## Public API

- `swims(kind)`: a beast on `body::Plan::Fish`; `mob::kind_footing` gives it `clearance::Footing::Aquatic`. The fish, eel and shark (PR 20).
- `paddles(kind)`: the mute swan, at home on the water and on land alike: `mob::kind_footing` gives it `Footing::Swims`, by which mobs may stand in deep water (`movement`'s `sized_step.rs`). It is no swimmer (`swims` is false), so blows reach it from the bank, and the server moves it over water as quickly as over land (`entities/on_ground.rs`).
- `in_water(level, at)`: someone standing in a wet cell (`Cell::is_wet`: deep water, shallows, mud), wading or swimming. `combat::in_reach` lets blows pass between a swimmer (`Body::swimming`) and someone else only while the other is in the water.

## Depends on

- `body` (`Beast`, `Plan`), `creature`, `dungeon`, `spot`.

## Used by

- `mob` (`kind_footing`), `combat` (`reach.rs`), the server's `entities/notice/swim.rs`, the client's `abilities` (reach prediction).

## Notes

Decisions (bestiary PR 19): a fish may be in deep water and the shallows (`clearance::swims_in`: the sea, lakes, rivers, the wilderness's sea and rivers alike), never mud, ice, lava or holes. A wading player beside one can be bitten and strike back; one on the bank can neither. Shots and spells reach it as anyone. Players never swim this way (good swimmers keep `Footing::Swims`). Placing them (bestiary PR 20) is `mob`'s: natives in the wilderness's water (`wild_den.rs`), fish and eels in sites' (`swimmers.rs`). A fleeing or hunting fish after someone on land goes by the water beside them (`pathfinding::DistanceMap`), and knockbacks keep it in the water (`spell::knocked_to_by`).
