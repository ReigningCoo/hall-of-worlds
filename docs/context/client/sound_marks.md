# client: sound_marks

Sound markers (sound effects plan PR 2, owner's design 2026-12-21): each sound heard on the level drawn where it was made, so the player sees where and how loud. A translucent white circle, 2 arcs either side (3 for loud ones), and a waveform from the circle's edge out past the arcs on both sides, standing centred on the sound and facing the camera (the shader builds it from the view's right and up, drawn over the ground and walls), showing as strongly as it was heard and fading over a second; a sound made off the screen pinned at its edge in its direction. Settings › Audio's Sound Markers decides when: Off, Only Sneaking, On (the default). Works with sound muted (it reads `common::SoundHeard`, which `sfx` sends whatever the volumes and whether or not a key has a sound); never for interface sounds. Not hearing itself (`sfx`'s `hearing.rs`, `shared::noise::heard_share`).

## Files

- `crates/client/src/sound_marks/mod.rs`: `SoundMarksPlugin`: the material, `take_heard` and `expire_marks` in `Update` on levels (`GameView::Dungeon`), `show_pins` in `PostUpdate` after transforms and before the interface's layout, `clear_marks` on leaving levels.
- `sound_marks/look.rs`: `LIFE` (1 s), `strength` (how strongly a share shows: at least 0.15, so the faintest is seen), `arcs` (3 from a share of 500, else 2), `left` (what is left of it after an age).
- `sound_marks/material.rs`: `MarkMaterial` (unlit, blended, no depth write, no prepass or shadows; one `vec4`: strength, Bevy's wrapped clock when heard, arcs, Reduce Motion), one per marker, made once and never changed.
- `sound_marks/spawn.rs`: `Mark` (component: when heard, strength, its pin), `MarkQuad` (the one half-cell quad every marker lies on), `take_heard` (a marker per `SoundHeard` while `AudioPrefs::markers` shows them, `common::Sneaking` for Only Sneaking; at most `MOST` (32), the oldest going first; laid on `DrawnGround` at the place, on the bent Hall's floor there), `expire_marks`, `clear_marks`.
- `sound_marks/pins.rs`: `pinned_at` (where on the screen's edge a point off it is pinned, along the line from the middle), `show_pins` (each marker projected through `view3d::ViewCamera`: off screen a small round node at the edge, faded with it; on screen none). Plain interface nodes placed by projection, as `sneak_eye`'s eye and `damage_numbers`.
- `crates/client/assets/shaders/sound_mark.wesl`: the circle, arcs and waveform drawn from the quad's UVs; the fade and the waveform's movement from `globals.time` (still with Reduce Motion), so nothing is written to the material while it shows (decisions 2026-11-27).

## Public API

- `SoundMarksPlugin`. It reads `common::SoundHeard` and `AudioPrefs::markers` (`SoundMarkers`).

## Depends on

- `common`: `SoundHeard`, `Preferences` (`audio.markers`, `graphics.reduce_motion`), `Sneaking`, `DrawnGround`, `HallBend`, `SmoothPosition`, `ViewTurn`, `GameView`. `dungeon_map`: `CELL_SIZE`. `view3d`: `ViewCamera`. `player`: `Player`.

## Used by

- `lib.rs` only.

## Notes

- A flat cue, not a model: no black outline.
- The marker's clock is Bevy's `Time` (`elapsed_secs_wrapped`, as `globals.time`); the shader adds an hour back when the clock wraps.
