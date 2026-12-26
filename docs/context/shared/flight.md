# shared: flight

Which mobs fly and how high (bestiary PR 17): the rules both sides share for flying movers. Movement itself is `clearance`'s `Footing::Flies` and `movement`'s `*_by` functions; the server keeps each flyer's height (`entities/flight.rs`), the client draws it (`animation`'s `flight.rs`).

## Files

- `crates/shared/src/flight.rs`: `Flight`, `LAND_AFTER_TICKS`, `flies`, `melee_reaches`, `Aloft`, `Flight::next`. Tests in `flight/tests.rs` (flyers over water, holes, lava and fences where walkers can't; walls and closed or locked doors stopping them; landing and swooping; reach).

- `flight/walker.rs` (dragons plan PR 3): `walks_too(kind)` (dragons and wyverns) and `Flight::next_walking`: on the ground most of the time, up for at most 5 seconds at once wherever it can land, then walking at least 10 seconds in a fight and 20 otherwise. In a fight (PR 4) it goes up even standing still, High for the first 2.5 seconds and then Low, to swoop (the server's `entities/swoop.rs`). The server's `fly_all` uses it in place of `next` for those.

## Public API

- `Flight { Landed, Low, High }`: how high a flyer is now, sent in `mob::EntityLook::flight` and `ServerMessage::Flight`.
- `flies(kind)`: whether mobs of a kind fly (`mob::kind_footing` gives them `clearance::Footing::Flies`): the pigeon, and the wild birds (crow, raven, hawk, eagle, owl, vulture) and the bat (bestiary PR 18), and dragons, winged or not, and wyverns.
- `melee_reaches(flight)`: false only while `High`; `combat::Body::flying` uses it, so blows reach a flyer low or landed, never high. Ranged attacks always reach.
- `Aloft { moved, fighting, still_for, since, can_land }` and `Flight::next(now)`: rises High to travel, comes Low with a target, lands after `LAND_AFTER_TICKS` (60, a first guess) still over ground it could stand on; landed and still it stays down.

## Depends on

- `creature`: `CreatureKind`.

## Used by

- `mob` (`kind_footing`, `EntityLook::flight`), `combat` (`reach.rs`), `protocol` (`ServerMessage::Flight`), the server's `entities/flight.rs`, the client's `common::Flies` and `animation`.

## Notes

Decisions (bestiary PR 17): only unpenned pigeons fly; a penned flyer (a dovecote's) walks, so it stays in its pen (the server's `Mob::mover`). Chickens, ducks, geese, turkeys, guineafowl and quail walk; birdfolk walk, as players of their kind do. Players never fly (Levitate is unchanged). The floating eye has `Footing::Flies` (over water and holes) but no `Flight`: it keeps its one height, always in reach, never landing. A flyer's height is not saved: a loaded one starts Landed. Bestiary PR 18: every wild bird and the bat fly; a roosting one (`behaviour::Active`, the server's `entities/flight/roost.rs`) lands as soon as it is still.
