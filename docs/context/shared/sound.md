# shared: sound

Sounds the server tells players of (sound effects plan PR 3, owner's decisions 2026-12-21): what a player hears but can't see made, by class, and who listens for a player. What is in sight the client plays itself (`client: sfx`); the server keeps no state of sound and checks nothing about it (`docs/context/design/looks-sound.md`). Not the hearing rule itself (`noise::heard_share`).

## Files

- `crates/shared/src/sound.rs`: `SoundClass` (Footsteps, `Blow(Loudness)`, Spell, Door, DoorKicked, Call, Shot, Impact, Trap, `Key(String)` for servers and mods; `of(noise)`: a blow's loudness from how far it carries; noisy work is `Key(WORK_KEY)`, "heard.work", and a coin heap `Key(COINS_KEY)`, "heard.coins"; `key(text)`: none if empty or past `MOST_KEY` (64) characters; `is_fit`, which a client checks), `SoundNews { class, at: Spot, loudness }` (`loudness`: how loud it was heard, per mille), sent as `ServerMessage::Sound`.
- `sound/listen.rs`: `LISTEN_CELLS` (20), `Listener { at, hearing }`, `best_share` (the loudest any listener hears a noise, per mille, by `noise::heard_share`, no roll), `gather` (the player, and others within `LISTEN_CELLS` of them). Moved here from the client's `sfx/hearing.rs` so both sides use one rule.

## Public API

- Everything above.

## Depends on

- `noise` (`Noise`, `Source`, `Loudness`, `Hearer`, `heard_share`), `creature::Acuity`, `dungeon::Level`, `spot`, `rng::Seed`.

## Used by

- `protocol` (`ServerMessage::Sound`).
- server: `entities/heard.rs` (what each player hears but can't see, `make_sound`).
- client: `sfx` (`hearing.rs`, `play.rs`: cues in sight; `heard.rs`: `heard.*` keys for classes).

## Notes

- A player's companions and group members listen for them, each with their own kind's hearing; the loudest decides.
