# client: inn_glints

Faint glints where The Way Inn is gone into and left (owner, 2026-12-06): many small flecks like mica in a sheet of glass on the Hall's way-in tiles (the void beyond the walkway's edge, `shared::hall::inn_way`) and over the inn's entrance door's threshold. Drawing only: clicking and stepping are `dungeon_map`'s and `player`'s. All the moving is in the shader; nothing runs on the frames between changes.

## Files

- `src/inn_glints/mod.rs`: `InnGlintsPlugin`; registers the material, places and shows the quads in `GameView::Dungeon` after `View3dSystems::Place`, removes them on leaving it.
- `src/inn_glints/material.rs`: `MicaMaterial` (unlit, blended, no depth write, no prepass or shadows; one `vec4`: `x` Reduce Motion, `y` the glass's alpha), `MicaLooks` (the one cell-sized quad and two materials, the Hall's with a faint pane, `GLASS`, the door's without, made on first use), `follow_motion` (writes a material only when Reduce Motion changes).
- `src/inn_glints/targets.rs`: `Glint` (`WayIn`, `WayOut`), `glinting` (the cells from `LevelInfo`: the Hall's way-ins on the stretch by `origin`, the entrance on the inn's ground floor).
- `src/inn_glints/place.rs`: `Glints` (the quads lying, by cell), `place_glints` (laid and taken away only when `CurrentDungeon` changes, put back when `HallBend` or `DrawnGround` does; the door's half a cell inside, `INSIDE_DOOR`, as a closed door hides its own floor), `show_glints` (the door's only while its cell is in sight, `dungeon_map::Shown`, checked when sight changes), `remove_glints`.
- `assets/shaders/mica.wesl`: the flecks: the quad's UVs in a 12 × 12 grid, each square hashed to nothing or one thin lopsided diamond (offset, size, turn, a tilted face); almost invisible at rest, a short flash every few seconds at its own moment by `globals.time` (none with Reduce Motion), and a shimmer when the tilted face turns a light towards the view.

## Public API

- `InnGlintsPlugin`. Nothing else.

## Depends on

- `common`: `CurrentDungeon`, `HallBend`, `DrawnGround`, `Preferences` (`graphics.reduce_motion`), `GameView`.
- `dungeon_map`: `CELL_SIZE`, `Shown`. `view3d`: `View3dSystems::Place`.
- `shared`: `hall::inn_way`, `inn::spots::ENTRANCE`, `inn::GROUND`.

## Notes

- Colours blend in linear space, so over the Hall's black even a tiny alpha shows: the pane's 0.03 was a grey square, 0.006 a dark one; it is 0.002.
- The uniform is a whole `vec4` (WebGL 2's 16 bytes).
