# client: sfx

Sound effects (sound effects plan PR 1 of 6): any module sends a `common::SoundCue` by dotted key (`ui.press`, `step.grass`, `combat.hit.cut.metal`), and this plays what the sound banks have for it, or for its nearest parent key (`combat.hit.cut`, then `combat.hit`), and nothing if none has. So every hook can be in place before it has a sound, and a mod only adds bank entries. Played through Bevy's own audio on a channel (Effects, Ambience, Interface) at `sound::ChannelVolumes`' gain; cues made on the level are panned to their side of the screen and quietened by distance; `SoundLoop` holds one playing round and round. The interface's hooks are `dom`'s (controls, panels and dialogs) and `notices`'. Client-only, never game state (`decisions.md`).

## Files

- `crates/client/src/sfx/mod.rs`: `SfxPlugin`: the bank asset and loader, the resources, `load_banks` in `Update`, then `play_cues` and the loops' systems chained in `Last` (so cues sent anywhere earlier in the frame play that frame).
- `crates/client/src/sfx/bank.rs`: `BankFile` (a `.sounds.ron`: `sounds`, key to `BankEntry`), `BankEntry` (`files`: variants, one at random; `gain`; `pitch`: how far it may stray, as a share; `channel`; `looped`), `merge` (later banks' keys replace earlier ones'), `resolve` (the key itself, else its parents; an entry with no files counts as none).
- `crates/client/src/sfx/loader.rs`: `BankAsset`, `BankLoader` (`sounds.ron`).
- `crates/client/src/sfx/library.rs`: `GAME_BANK` (`sounds/banks/game.sounds.ron`), `load_banks` (natively every bank in `sounds/banks/`, the game's first and mods' after by name, as `music/library.rs` loads playlists; in a browser only the game's; a bank that can't be read is warned of and left out), `Sounds` (the merged bank and its files as `AudioSource` handles, loaded only once `SoundSwitches::sound` is on), `SoundKeys`.
- `crates/client/src/sfx/play.rs`: `play_cues` (each cue resolved, gained by its entry, the cue, distance and its channel, refused past `PER_KEY` (4) of one key or `IN_ALL` (24) playing, a variant picked and played once with its pitch spread), `Voice` (a one-shot playing, by key), `spawn_listener` (one `SpatialListener` at the origin, ears along `x`), `Hearer` (the player's `SmoothPosition` and `common::ViewTurn`: gain left after distance and the direction to put a sound in), `Dice` (a tiny xorshift for variants and pitch, needing no agreement with anything), `pitch`.
- `crates/client/src/sfx/place.rs`: `REACH` (30 cells), `distance_gain` (full where the player stands, falling as a square to nothing at `REACH`), `heard_from` (the side of the screen a sound is on, as a point one unit from the listener, so Bevy pans it without quietening it further: its spatial audio quietens by the inverse square of each ear's distance, capped at 1).
- `crates/client/src/sfx/loops.rs`: `SoundLoop { key, at, gain }` (component), `LoopVoice` (the looping audio, a child of its entity), `start_loops` (on a new or changed `SoundLoop`), `stop_loops` (its audio goes with the component; despawning the entity takes the child too), `follow_loops` (each loop's sink follows its channel's volume and the player's distance; its side follows the player and the view).
- `crates/client/src/sfx/log.rs`: `SoundLog` (the last 50 cues, oldest first, each also logged at `debug`), `CueRecord` (key, resolved key, file, channel, place, gain, outcome), `CueOutcome` (Played, Unmapped, Silent, TooFar, Limited).
- `crates/client/src/sfx/debug_api.rs` (debug API only): `client.sounds {play?, clear?}`.
- `crates/client/assets/sounds/banks/game.sounds.ron`: the game's bank; a test checks every file it names exists. So far the interface's keys, from Kenney's CC0 packs in `assets/sounds/ui/` (credited in `assets/ATTRIBUTION.md` and `docs/credits.md`); the originals are kept in `D:\how-downloads\sounds\` on the owner's machine.

## Public API

- `SfxPlugin`.
- `SoundKeys(Vec<String>)` (resource): every key the banks name, in order (the debug menu's Sound Cues panel).
- `SoundLog` (resource) with `CueRecord`, `CueOutcome`: what the last cues resolved to.
- `SoundLoop { key, at, gain }` (component): put on any entity to hold a looping sound while it is there.
- In `common` (`common/audio.rs`): `SoundCue { key, at, gain }` (message; `SoundCue::plain(key)` for the interface, `SoundCue::at(key, place)` for the level, in cells), `SoundChannel` (Effects, Ambience, Interface).

## Hook keys so far

`ui.press`, `ui.switch`, `ui.switch.details`, `ui.slide`, `ui.key`, `ui.choice` (`.tab`, `.select`, `.toggle`, `.colour`), `ui.panel.open`, `ui.panel.close` (`dom`); `ui.notice` (`notices`).

## Depends on

- `common`: `SoundCue`, `SoundChannel`, `SoundSwitches`, `SmoothPosition`, `ViewTurn`. `sound`: `ChannelVolumes`. `player`: `Player`. Bevy's audio (`AudioPlayer`, `PlaybackSettings`, `SpatialListener`, `AudioSink`), `ron`.

## Used by

- `debug_menu` (Sound Cues panel: `SoundKeys`, `SoundLog`); `dom` and `notices` send cues.

## Notes

- `GlobalVolume` (General) is taken by Bevy when a sound starts; changing it later doesn't reach one-shots already playing, which are short. Loops follow their channel's volume themselves.
- A cue whose file hasn't loaded yet is still spawned: Bevy plays it once the file is in.
- In a browser, sound effects go through Bevy's own audio output (music has its own, `music/web_out.rs`); untried there.
