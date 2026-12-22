# client: sound

Whether this run plays sound at all, and the volumes chosen in Settings, Audio, put into play. Plays nothing itself: `music` and `sfx` (sound effects) read what is here. Sound is client-only, never game state.

## Files

- `crates/client/src/sound/mod.rs`: `SoundPlugin`: inserts `common::SoundSwitches` from the environment, `MusicVolume`, and runs `apply_volumes` in `Update`.
- `crates/client/src/sound/switches.rs`: `from_environment`: `HOW_SOUND` (off by default in debug builds, on in releases: `SOUND_BY_DEFAULT`) and `HOW_MUSIC` (on by default), read with `server::option_on` natively; a browser has the defaults.
- `crates/client/src/sound/volume.rs`: `MusicVolume`, `gain` (a percentage squared, so the middle sounds about half as loud), `gains` (general and music, 0 while muted or switched off), `ChannelVolumes`, `channel_gains` (Effects, Ambience and Interface, each 0 while muted or `HOW_SOUND` is off; `HOW_MUSIC` leaves them alone), `apply_volumes` (Bevy's `GlobalVolume` from General, `MusicVolume` from Music, `ChannelVolumes` from the three channels, when `Preferences` or the switches change; both 0 on phones and tablets while the window isn't in focus, the game in the background).

## Public API

- `SoundPlugin`.
- `MusicVolume(f32)` (resource): the linear gain music plays at on top of `GlobalVolume`; 0 while Music is muted or `HOW_MUSIC` / `HOW_SOUND` is off, so whatever plays music can stop then.
- `ChannelVolumes { effects, ambience, interface }` (resource; `of(channel)`): each sound effect channel's linear gain on top of `GlobalVolume`, read by `sfx`.
- In `common` (`common/audio.rs`): `AudioPrefs` (`Preferences::audio`: `general`, `music`, `effects`, `ambience`, `interface` as percentages, 100, 60, 80, 60 and 50 at first, each with a `_muted` flag; `markers`: `SoundMarkers` (Off, OnlySneaking, On; `shown(sneaking)`), Settings' Sound Markers, read by `sound_marks`), `SoundChannel`, `SoundCue` and `SoundHeard` (`sfx`'s) and `SoundSwitches { sound, music }` (resource; `music_on()`), so `system_menu` reads them without depending on this module.

## Depends on

- `common`: `Preferences`, `AudioPrefs`, `SoundSwitches`. `server::option_on` (native).

## Used by

- `system_menu` (Settings, Audio) through `common`'s types; `music` reads `MusicVolume` and `SoundSwitches`; `sfx` reads `ChannelVolumes`.
