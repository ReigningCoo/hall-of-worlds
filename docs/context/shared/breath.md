# shared: breath

The rules of breath (dragons plan PR 2, `docs/context/design/mobs.md`): an area attack from the mouth, neither a blow nor a spell. Which creatures have one, what it is, its cone, what a shield keeps off, and its times. Rules only: the server (`entities/breath.rs`, `connections/cast/breath.rs`) chooses when and lands it. Numbers are first guesses.

## Files

- `crates/shared/src/breath/kind.rs`: `BreathKind` (Fire, Cold, Steam, Poison): `effects()` (the spells' effects it lands as), `skills(percent)`, `harm_percent()` (its share of the spells' harm).
- `breath/breather.rs`: `Breather { share, mouths, reach, half, skill }` and `breather(kind)` (`None` for a kind that never breathes), `breath_of(kind, id, mouth)`, `breath_attributes` (Toughness for all nine), `WIND_UP_TICKS`, `RECOVER_TICKS`, `WAIT_TICKS`.
- `breath/way.rs`: `Mouth` (`of(body, heading, aside)`), `Way` (three dimensions), `Aim::at(body, target)`.
- `breath/cone.rs`: `Cone::of(body, aim, breather)`: `catches(level, body)`, `cells(level, relief)`, `ends(level)` (`ENDS` lines across it, each to its reach or a wall: what it is drawn by).
- `breath/shelter.rs`: `Fighter::breath_past_shield(sector)` (per mille), `sheltered(before, resisted, past)`.

## Depends on

- `spell` (effects, skills, `ahead` and `wall_stop`), `combat` (`Body`, `Fighter`, `shield_share`, `LEAST_TAKEN`), `shield`, `hit_location`, `facing`, `spot`, `dungeon`, `relief`, `skill`, `sheet`, `id`.

## Used by

- `protocol` (`BreathNews`), the server, and the client (`common::Breathing`, `animation`, `dungeon_map`'s `spell_fx`, `sfx`).

## Notes

- To give a kind a breath, add it to `breather`. Several heads are `mouths` above 1, each rolling a breath of its own; `Mouth::of`'s `aside` sets a mouth to one side (`Cone::of` uses the middle only so far, and the server draws mouth 0).
- From the air the cone slopes: `Body::height` counts in all of it. Its cells are those on the ground it reaches.
- `breath_of` rolls from the id apart from the looks, so colour never tells (owner).
