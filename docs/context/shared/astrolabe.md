# shared: astrolabe

Choosing on the Astrolabe in The Way Inn's foyer ([the endgame](../endgame.md)): what a player asks of their own, and the rules both sides go by. The piece itself is `shared::furniture`, and what it is set to is kept by the server.

## Files

- `crates/shared/src/astrolabe.rs`

## Public API

- `AstrolabeAsk` (in `ClientMessage::Astrolabe`): `Turn { forward }` (a hand), `Planet { seed }` (the window), `Rune { at, from, to }` (`from`: what the client saw there), `Beyond(TriedKey)` (eight runes, an address longer than a gate's), `Close`.
- `can_go_longer(KnownRunes)`: whether the longer address is offered: 8 runes known, whichever they are, so that it says nothing of the key.
- `dialled(GateCode) -> Dialled::{Gate(GatePlace), Nowhere}`: what an address leads to.
- `in_reach(floor index, Spot)`: whether someone stands at it, on the ground floor and near enough to any cell of it. The entrance door's cell is in reach.
- `turned(GatePlace, forward)`: the planet's next gate or the one before, round all 8.
- `visited_planets(gate numbers)`: the planets of the gates gone through, by seed. `planet_gate(seed)`: the gate the window goes to, the planet's first, whose runes are its name.
- `changed(GateCode, KnownRunes, (at, from, to)) -> Option<GateCode>`: a rune changed, if both are known and `from` is still there.

## Depends on

- `hall`, `inn`, `rune`, `spot`, `world_gate`, `potion` (`COLLECT_REACH`).

## Used by

- `protocol`; the server's `dark_gates/choosing.rs`; the client's `common` (`Astrolabe::in_reach`) and `astrolabe/panel`.

## Notes

- The key to what lies beyond the Hall (`rune::BeyondKey`) isn't a `Dialled`: being a rune longer than a gate's address, it has an ask of its own, which only the server can judge.
- An address that is no gate's is never kept: only gates are saved, so nobody can be shut in the inn for good.
