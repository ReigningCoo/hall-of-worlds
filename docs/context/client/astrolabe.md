# client: astrolabe

The Astrolabe in The Way Inn's foyer (endgame): a wedge of the gates' marble with the runes of the gate the player comes out of the inn opposite, golden handprints and a crystal with that gate's planet in it. Each player sees their own. The server decides what it is set to and where one comes out, and the piece on the level (`shared::furniture::Furniture::Astrolabe`) is what blocks. Its panel is for choosing: it only asks (`shared::astrolabe`), and shows what the server then says.

## Files

- `src/astrolabe/mod.rs`: `AstrolabePlugin`; its systems in order.
- `news.rs`: `read_server`: `GateNews::Astrolabe`, `NoGate` and `Beyond` into `common::Astrolabe`, forgotten on `Welcome`.
- `look.rs`: `CrystalLook` (the gate shown, how smeared its planet is and how cracked the crystal, as `hall_view::Ease`s; or something beyond the Hall answering, in place of any gate), `aim` (from the gate's state and whether dark gates work for the player), `follow` (another gate at once, the same one over 3 s).
- `place.rs`: `Standing` (the one on the level shown), `place` (stood up when the inn's ground floor is shown, on the piece's cells and turned as it faces), `show` (lit in sight, sepia with a black crystal from memory), `carve_runes` (the runes' meshes, again when the address or the runes known change), `ground` (its patch, for `dungeon_map`'s shade), `remove`.
- `shape.rs`: `Shape`, triangles in cells: `mesh` (with `stone_coords`), `sepia_mesh`. `wedge.rs`: the plinth and block, their black outline (`grown`: every face moved out), `Front` (places on the leaning front), `HEIGHT`. `runes.rs`: a known rune gold between black edges, an unknown one hollow bare stone between them. `hands.rs`: both handprints. `ring.rs`: the golden ring, and the crystal's face with its coordinates from the middle.
- `stone.rs`: `AstrolabeStone` (`assets/shaders/astrolabe_stone.wesl`: `veins.wesl` lit by `model_light.wesl`), `follow` (from `common::ModelsLitBy` and Reduce Motion).
- `planet.rs`: `Planet` (a `planet_view::PlanetPicture`, begun when the Astrolabe first comes into sight, dropped with it), `fill`.
- `crystal.rs`: `CrystalMaterial` (`assets/shaders/crystal.wesl`; what is in it, shared with the panel, is `crystal_look.wesl`), `CrystalParams`, `follow` (written only when what it shows changes).
- `panel/` (`PanelPlugin`), one file each:
  - `open.rs` (`common::UseAstrolabe`: opens it in reach, else walks up first, as for benches), `close.rs` (Esc, its button, out of reach or off the level; tells the server `Close`), `fab.rs` (Use in the menu of choices).
  - `markup.rs` (`ASTROLABE`: `astrolabe/window`, `back`, `on`, `rune0` to `rune6`, `pick0` to `pick31`, `longer`, `place0` to `place7`, `dial`, `answer`, `planet.<row>`), `state.rs` (`Panel`, `Open`, `More`: what is under the address), `press.rs` (presses into asks), `longer.rs` (the address longer than a gate's: `Longer`, its eight places, and the words for what came of dialling it), `show.rs` (`Shown`, compared so only changes are made), `words.rs` (what the address leads to, and what can be done or why nothing can).
  - `pictures.rs` (`PanelPictures`: runes glowing, known, unknown or being changed, and the hands, drawn in code once each), `paint.rs` (puts them on the buttons), `reveal.rs` (scrolls down to what is new in a short window), `crystal.rs` (`assets/shaders/crystal_panel.wesl`), `marble.rs` (`marble_panel.wesl`, over the panel's own stone colour).
- `debug.rs` (feature only): `client.astrolabe`.

## Public API

- `AstrolabePlugin`, `HEIGHT` (cells) and `ground(piece, origin)`, for `dungeon_map`'s pointing and shade.
- `common::Astrolabe { code, gate, answers }` is what it shows: runes, and the gate they are if they are one's. A `code` with no `gate` is black. Opening the panel is `common::UseAstrolabe`.

## Depends on

- `dom` (the panel; `panel.stone`, `button.stone`), `player` (walking up to it), `common` (`Astrolabe`, `UseAstrolabe`, `FabMenu`, `OwnEndgame`, `ModelsLitBy`, `CurrentDungeon`, `DrawnGround`, `Preferences`, `sepia`), `connection` (`FromServer`), `dungeon_map` (`CELL_SIZE`, `Shown`), `hall_view` (`Ease`, `VeinParams`, `stone_coords`, `VisitedGates`), `planet_view` (`PlanetPicture`), `surface_style`, `shared` (`astrolabe`, `hall`, `rune`, `dark_gate`, `furniture`, `protocol`).

## Used by

- `dungeon_map`.

## Notes

- **Whatever answers a longer address** is black with gold rings coming out of a small light, still under Reduce Motion (`CrystalParams.look.w`). It goes with the next press, on closing the panel or on walking off, and shows in the crystal on the piece too.
- The globe is traced in the fragment shader from the flat picture, so there is no second camera or scene: it costs the pixels it covers, and nothing out of view. All the moving is by the shader's clock; a turn takes 45 s, a whole number of them in the hour that clock wraps at.
- The smear is torn bands that stay put while the planet turns under them, so under Reduce Motion, with nothing turning, it still reads as broken; so do the cracks.
- Its front is as far out as the piece blocks (`clearance::FURNITURE_FRONT`), checked by a test.
- The panel's pictures are set by code on the buttons built from its markup, as a built button's own `img` can't be changed by `Dom`.
- A rune's state is told by shape as well as colour: glowing (can be changed), gold with no glow (known, but no other to change it for), hollow (unknown), and red in a frame (being changed).
- The planet's picture is made while the panel is open even if the Astrolabe is out of sight.
- The uniforms are whole `vec4`s (WebGL 2's 16 bytes).
