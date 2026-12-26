# shared: rune

Runes as knowledge: which of the 32 a character knows, what crossing a recovering gate teaches, and the 8-rune key to what lies beyond the Hall ([the endgame](../endgame.md)). The runes themselves, gates' codes and how runes are drawn are in `shared::hall`.

## Files

- `crates/shared/src/rune.rs`: `pub use`s. In `rune/`: `known.rs` (`KnownRunes`), `learning.rs` (runes as hidden skills), `beyond.rs` (`BeyondKey`, `TriedKey`, `BEYOND_LENGTH` 8), `tries.rs` (`try_key`, `TRY_EVERY`, `TRIES`).

## Public API

A rune is its index in `hall::RUNES`, as in a `GateCode`.

- `skill_of(rune) -> Option<SkillId>`: its hidden skill, `runes/<name>`. `KnownRunes::of(&Skills)`: those whose best has ever been `KNOWN_PERCENT` (50). `teach(&mut Skills, rune)`: to 50% at least. `learn_from_gate(&mut Skills, GateCode) -> Option<u8>`: teaches the first unknown and gives every other rune of the address 5 points up to 75%.
- `KnownRunes` (worked out from skills, told to clients; 32 bits, none by default): `knows(rune)`, `learn(rune)`, `iter()` in `RUNES`' order, `first_unknown(GateCode)` (from the left: what crossing that gate teaches; `None` if all are known), `can_change(from, to)` (the Astrolabe's rule: both known).
- `BeyondKey([u8; 8])`: `new(server seed)`, 8 different runes, the same every time for a server; `can_be_dialled(KnownRunes)`, once all 8 are known; `is(TriedKey)`, yes or no.
- `TriedKey([u8; 8])` (sent by clients): what a player tries. `can_be_tried(KnownRunes)`: all known, none twice.
- `try_key(whole, now)`: a try spent, 5 together and then one each 10 minutes of action time; `whole` is saved with the character.

## Depends on

- `shared::hall` (`GateCode`, `RUNES`), `shared::skill`, `shared::rng`.

## Used by

- The server's `dark_gates` (learning, and what is known), `protocol` (`GateNews::Own`) and the client's `common::OwnEndgame`; `astrolabe` (`can_change`); `inscription` (`skill_of`). The server's `dark_gates` alone holds a `BeyondKey` (`store.rs`), for tries (`beyond.rs`).

## Notes

- **Known goes by the best a rune has been**, never its practice now, so rust takes none away. Percentages are never shown to players as numbers (owner).
- **The key is secret,** and never told to anyone, whoever dials it: it needs the server's secret seed, never a planet's, and `BeyondKey` can't be serialized on purpose, so sending or saving one takes a deliberate step. Its `Debug` hides it, and `TriedKey`'s hides what was tried, as asks are logged.
- 8 runes, one more than a gate's code, so it is never mistaken for a gate.
- A golden test holds one seed's key: changing how it is made changes every server's.
