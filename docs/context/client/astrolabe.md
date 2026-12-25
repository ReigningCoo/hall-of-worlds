# client: astrolabe

The Astrolabe in The Way Inn's foyer (endgame): a wedge of the gates' marble with the runes of the gate the player comes out of the inn opposite, golden handprints and a crystal with that gate's planet in it. Each player sees their own. Drawing only: the server decides what it is set to and where one comes out, and the piece on the level (`shared::furniture::Furniture::Astrolabe`) is what blocks. Its panel, for choosing, isn't built.

## Files

- `src/astrolabe/mod.rs`: `AstrolabePlugin`; its systems in order.
- `news.rs`: `read_server`: `GateNews::Astrolabe` into `common::Astrolabe`, forgotten on `Welcome`.
- `look.rs`: `CrystalLook` (the gate shown, how smeared its planet is and how cracked the crystal, as `hall_view::Ease`s), `aim` (from the gate's state and whether the player has won), `follow` (another gate at once, the same one over 3 s).
- `place.rs`: `Standing` (the one on the level shown), `place` (stood up when the inn's ground floor is shown, on the piece's cells and turned as it faces), `show` (lit in sight, sepia with a black crystal from memory), `carve_runes` (the runes' meshes, again when the address or the runes known change), `ground` (its patch, for `dungeon_map`'s shade), `remove`.
- `shape.rs`: `Shape`, triangles in cells: `mesh` (with `stone_coords`), `sepia_mesh`. `wedge.rs`: the plinth and block, their black outline (`grown`: every face moved out), `Front` (places on the leaning front), `HEIGHT`. `runes.rs`: a known rune gold between black edges, an unknown one hollow bare stone between them. `hands.rs`: both handprints. `ring.rs`: the golden ring, and the crystal's face with its coordinates from the middle.
- `stone.rs`: `AstrolabeStone` (`assets/shaders/astrolabe_stone.wesl`: `veins.wesl` lit by `model_light.wesl`), `follow` (from `common::ModelsLitBy` and Reduce Motion).
- `planet.rs`: `Planet` (a `planet_view::PlanetPicture`, begun when the Astrolabe first comes into sight, dropped with it), `fill`.
- `crystal.rs`: `CrystalMaterial` (`assets/shaders/crystal.wesl`), `follow` (written only when what it shows changes).
- `debug.rs` (feature only): `client.astrolabe`.

## Public API

- `AstrolabePlugin`, `HEIGHT` (cells) and `ground(piece, origin)`, for `dungeon_map`'s pointing and shade.
- `common::Astrolabe { code, gate }` is what it shows: runes, and the gate they are if they are one's. A panel only has to change it (a `code` with no `gate` is black) and ask the server.

## Depends on

- `common` (`Astrolabe`, `OwnEndgame`, `ModelsLitBy`, `CurrentDungeon`, `DrawnGround`, `Preferences`, `sepia`), `connection` (`FromServer`), `dungeon_map` (`CELL_SIZE`, `Shown`), `hall_view` (`Ease`, `VeinParams`, `stone_coords`), `planet_view` (`PlanetPicture`), `surface_style`, `shared` (`hall`, `rune`, `dark_gate`, `furniture`, `protocol`).

## Used by

- `dungeon_map`.

## Notes

- The globe is traced in the fragment shader from the flat picture, so there is no second camera or scene: it costs the pixels it covers, and nothing out of view. All the moving is by the shader's clock; a turn takes 45 s, a whole number of them in the hour that clock wraps at.
- The smear is torn bands that stay put while the planet turns under them, so under Reduce Motion, with nothing turning, it still reads as broken; so do the cracks.
- Its front is as far out as the piece blocks (`clearance::FURNITURE_FRONT`), checked by a test.
- The uniforms are whole `vec4`s (WebGL 2's 16 bytes).
