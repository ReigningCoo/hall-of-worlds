# client: hall_view

The Hall of Worlds' own looks on top of what `dungeon_map` draws (its marble floor, slab edges and light are `dungeon_map`'s, by `LevelKind::Hall`): the World Gates' models on their ledges, with their codes in runes (at any zoom) and water running down their openings, blue, or orange for gates the player has gone through (either way); the camera reaching 25% further and tilting no lower than 18°, so the floor always runs off the top of the screen and the Hall seems endless. `GateModel` builds the gates, for World Gate pois on the world map too.

## Files

- `crates/client/src/hall_view/mod.rs`: `HallViewPlugin` (always: `read_server`, `colour_water`, `run_water`; in `GameView::Dungeon`: `place_gates`; `remove_gates` on leaving it; after `View3dSystems::Place`: `hall_reach`), `in_hall`, `pub use GateModel`, `GateWater`, `VisitedGates`.
- `hall_view/water.rs`: `GateWaterMaterial` (standard + `Sliding`, shader `assets/shaders/gate_water.wesl`): the picture slides down `FLOW` pictures a second by Bevy's clock (`globals.time`), so the material changes only when sliding starts or stops (a material changed every frame made the web build make new buffers every frame).
- `hall_view/visited.rs`: `VisitedGates` (resource, from `ServerMessage::VisitedGates`), `GateWater(place)` (component on any gate's water sheet, Hall or world map), `WaterMaterials` (the blue and orange materials every gate shares, made at start), `colour_water` (puts the right one on new water, and on all of it when `VisitedGates` changes).
- `hall_view/place.rs`: `Gates` (resource: the gate entities standing, by cell as the client counts it, and their shared unlit stone), `place_gates` (when `CurrentDungeon` changes: one per `shared::hall::GatePlace` in the stretch, with the cells' `x + origin`, runes and water (a `GateWater`) as children; in the wilderness one per World Gate in the window (`CurrentWorld::gates`), on the middle cell of its point, built as the Hall gate it leads to, and given a white `LightSource` of `GATE_LIGHT_RADIUS` (8 cells, owner) with `MapPosition` / `SmoothPosition` at its cell, so `dungeon_map` lights the ground and tokens round it as the world map's gate light does; anywhere else, none), `run_water` (turns both waters' sliding on while gates stand in the Hall and off otherwise, so the world map's stand still; the shader slides them by itself, `water.rs`), `remove_gates`.
- `hall_view/raise.rs`: `raise_gates` (chained after `place_gates`: each gate on its cell's ground, `common::DrawnGround`, and moved and leaning with `common::HallBend`'s bend and twist, when gates, heights or the bend change; `Gates::standing`).
- `hall_view/bend.rs`: `set_bend` (every frame, before `View3dSystems::Place`: `common::HallBend::on(origin)` while the Hall is the view shown, off anywhere else, written only when it changes). The Hall drawn bent (owner, 2026-11-22): its walkway swings gently sideways and up and down along its length, drawing only (see `common.md`); it is twisted round its middle line too, the view rolling with the floor under the player (`view3d`).
- `hall_view/sight.rs`: `hall_reach` (in the Hall `OrbitCamera::set_reach(REACH)` 1.25 and `set_lowest_pitch(LOWEST_PITCH)` 18°: at the furthest zoom the top of the screen then meets the floor about 72 tiles past the player, within the 75 `site` holds each way; at the usual 10° the top of the screen is level and no number of tiles would do. Usual values elsewhere). Owner: this rather than a fade (tried as an overlay, fog, darkening and transparency).
- `hall_view/worn.rs`: The Way Inn's hint (owner: drawing only, very slight): `Worn` (resource: the patches lying, by cell), `place_worn` (in `GameView::Dungeon`, after `set_bend`: when `CurrentDungeon` changes, a faint soft warm grey patch, `WEAR`, a generated soft-edged picture on an unlit blended quad, on each edge tile in front of a way into the inn (`shared::hall::inn_way_behind`), towards its edge; moved with `HallBend` when it changes), `remove_worn` on leaving the view. The way-in tiles themselves glint: `client: inn_glints`.
- `hall_view/gate.rs`: `GateModel` (triangles with a normal and colour each: `frame(design)`, `runes(design, code)`, `size(design)`, `triangles()`, `mesh(scale)`, light baked into the colours for unlit materials; `water(design, scale)` and `water_picture(visited)` (for `visited.rs`): the opening's sheet with picture coordinates, half see-through blue (or orange) with paler streaks, tiling every half cell, drawn from both sides). In `gate/`: `profile.rs` (each `GateDesign`'s opening: jambs, then its top as points round from the left), `frame.rs` (the slab round it, filled along rays from the jambs' tops; `band`, `outline`), `water.rs` (the sheet: a fan over the opening from the jambs' tops), `runes.rs` (the code inlaid on both faces from `shared::hall::RUNE_STROKES`, mirrored on the back, each stroke on a black outline, owner).

## Public API

- `HallViewPlugin`.
- `VisitedGates` (resource: the `GatePlace::number`s of gate pairs gone through), `GateWater(place)` (put it on a gate's water sheet, with no material: `hall_view` colours it).
- `GateModel`: units are cells, `x` along the frame, `y` up, `z` through it, standing on the origin; the frame 1.14 cells wide (`HALF_OPENING` 0.45 and `POST` 0.12, owner), up to about 1.6 cells tall by design. For the world map's World Gate pois when they come (`triangles()` suits `poi_model`'s pictures, `mesh(scale)` its meshes).

## Depends on

- `common` (`CurrentDungeon`, `CurrentWorld`, `GameView`, `HallBend`, `MapPosition`, `SmoothPosition`, `LightSource`), `shared::wilderness` (`SCALE`), `connection` (`FromServer`), `dungeon_map` (`CELL_SIZE`), `view3d` (`OrbitCamera`, `ViewCamera`, `View3dSystems`), `player` (`Player`), `shared::hall`, `shared::protocol` (`LevelKind`).

## Used by

- `world_map` (`GateModel`, `GateWater`, for World Gate tokens).

## Notes

- Runes are never a font (owner): every rune anywhere comes from `RUNE_STROKES`, so they always look the same. An interface showing codes should draw the same strokes.
- The frame's faces are filled between the opening and the outline along rays from `(0, SPRING)`, so every design's top must go round monotonically as seen from there; points are added where rays meet the outline's corners (exactly, by intersection). Tests check every design stays in its outline, faces point the way they say, the front's area is the outline less the opening, and the runes fit the band.
