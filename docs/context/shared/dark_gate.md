# shared: dark_gate

Which of a planet's 8 World Gates is dark, how a relit one comes back, and when the next goes dark ([the endgame](../endgame.md)). Rules only: it keeps nothing and knows nothing of players.

## Files

- `crates/shared/src/dark_gate.rs`: `RECOVERY_TICKS` (an hour), `RESPITE_TICKS` (24 hours). In `dark_gate/`: `planet.rs` (`DarkGates`, `Relit`), `state.rs` (`GateState`, `PlanetGates`), `recovery.rs` (the curve, `LAST_RECOVERY`, `FULL_RECOVERY`), `guards.rs` (who guards a dark gate) with `guards/posts.rs` (where they stand).

## Public API

- `DarkGates::new(server seed)`: every planet's, on one server. `on_planet(planet, relit, now) -> PlanetGates` (`Dark(entrance)`, `Recovering { entrance, share }`, `AllWorking`), `state(GateAddress, relit, now) -> GateState` (`Working`, `Dark`, `Recovering { share }`), `relight(GateAddress, relit, now) -> Option<Relit>`: what to keep from then on, `None` unless that gate is dark now.
- `Relit { entrance, round, at }` (saved): a planet's last relighting, all there is to keep; a planet never touched has none. `restored_at()`, `next_dark_at()`.
- `DarkGates::guards(planet, relit, now) -> Option<(round, Guards)>`: who guards the planet's broken gate, the same from its going dark until it is restored. `Guards`: `kind` (all of one kind), `loner`, `count(quarters)` (the boss included), `post(slot)` (cells from the gate's and the way it watches; 0 is the boss), `spawn(slot, quarters, position)`.
- Fights scale in quarters of a player: `PLAYER_QUARTERS`, `companion_quarters(CompanionKind)`. `RELIGHT_TICKS`, `RELIGHT_REACH`, `GUARD_RETURNS_TICKS`, `GUARD_LEASH` (how far guards leave their posts), `ROUSED_LEASH` (once one of them is harmed), `ARRIVE_FROM_GATE`, `FURTHEST_POST`.
- `share`: thousandths back, 0 to `LAST_RECOVERY` (900), then the gate is `Working`.

## Depends on

- `shared::hall` (`GateAddress`), `shared::world_gate` (`WORLD_GATES`), `shared::rng`, `shared::energy` (ticks).

## Used by

- The server's `dark_gates` (which keeps the seed and each planet's `Relit`), and `protocol` (`GateNews`, with `GateState`).

## Notes

- **One gate is dark, except from a relighting until 24 hours after the restoration**, when none is (the relit one is recovering for the first hour). The next is always another than the one just restored; nothing has to happen for it to go dark, as it is worked out from `Relit` and the time.
- **The server seed must be secret and never change.** Planets' own seeds are public, so anything made from those alone would tell everyone which gates are dark. `DarkGates`' `Debug` hides it.
- **Times are ticks of action time**, the server's one clock for all worlds: it stands still while a single player's game is paused or closed, so nobody loses the hour to learn a rune.
- The curve is a logarithm in whole numbers (fast, then slower: half way after about 7 minutes). Its last tenth comes back at once at the hour, so that being restored is a moment to see.
- **Guards all stand to one side of the gate, watching outwards**, so there is always a way in behind them: a test holds that nobody straight behind is in the sight of any that one player faces. `ARRIVE_FROM_GATE` must stay further than a post plus the keenest sight.
- Guards are rolled from the secret seed, so nobody can work out beforehand who they will meet. They carry nothing shot, thrown or drunk, as nothing they have is left when they die.
- A golden test holds the first dark gates of a seed: changing the hashing moves every server's.
