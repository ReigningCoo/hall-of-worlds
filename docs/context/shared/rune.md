# shared: rune

Runes as knowledge: which of the 32 a character knows, what crossing a recovering gate teaches, and the 8-rune key to what lies beyond the Hall ([the endgame](../endgame.md)). The runes themselves, gates' codes and how runes are drawn are in `shared::hall`.

## Files

- `crates/shared/src/rune.rs`: `pub use`s. In `rune/`: `known.rs` (`KnownRunes`), `beyond.rs` (`BeyondKey`, `BEYOND_LENGTH` 8).

## Public API

A rune is its index in `hall::RUNES`, as in a `GateCode`.

- `KnownRunes` (saved; 32 bits, none by default): `knows(rune)`, `learn(rune)`, `iter()` in `RUNES`' order, `first_unknown(GateCode)` (from the left: what crossing that gate teaches; `None` if all are known), `can_change(from, to)` (the Astrolabe's rule: both known).
- `BeyondKey([u8; 8])`: `new(server seed)`, 8 different runes, the same every time for a server; `can_be_dialled(KnownRunes)`, once all 8 are known.

## Depends on

- `shared::hall` (`GateCode`, `RUNES`), `shared::rng`.

## Used by

- The server's `dark_gates` (`KnownRunes`, saved with a character's `EndgameSave`), `protocol` (`GateNews::Own`) and the client's `common::OwnEndgame`; `astrolabe` (`can_change`). Nothing uses `BeyondKey` yet.

## Notes

- **The key is secret** until a character can dial it: it needs the server's secret seed, never a planet's, and `BeyondKey` can't be serialized on purpose, so sending or saving one takes a deliberate step. Its `Debug` hides it.
- 8 runes, one more than a gate's code, so it is never mistaken for a gate.
- A golden test holds one seed's key: changing how it is made changes every server's.
