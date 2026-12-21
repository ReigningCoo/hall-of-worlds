# client: inn_glints

Glints where The Way Inn is gone into and left (owner, 2026-12-06; made more visible 2026-12-09): flecks like mica on a slight golden tile, on the Hall's way-in tiles (the void beyond the walkway's edge, `shared::hall::inn_way`) and on the inn's way out: the two floor cells inside its entrance door (`inn::spots::WAY_OUT`) and the door's own cell (`inn::spots::ENTRANCE`; owner 2026-12-19: the Hall's golden tile at the inn's entrance too), which from the usual view shows as a golden doorstep below the closed door, hidden behind it only with the camera turned to look south. Drawing only: clicking and stepping are `dungeon_map`'s and `player`'s. All the moving is in the shader; nothing runs on the frames between changes.

## Files

- `src/inn_glints/mod.rs`: `InnGlintsPlugin`; registers the material, places and shows the quads in `GameView::Dungeon` after `View3dSystems::Place`, removes them on leaving it.
- `src/inn_glints/material.rs`: `MicaMaterial` (unlit, blended, no depth write, no prepass or shadows; one `vec4`: `x` Reduce Motion, `y` the golden tile's alpha, `GOLD`), `MicaLooks` (the one cell-sized quad and the one material every glint shares, made on first use), `follow_motion` (writes the material only when Reduce Motion changes).
- `src/inn_glints/targets.rs`: `Glint` (`WayIn`, `WayOut`), `glinting` (the cells from `LevelInfo`: the Hall's way-ins on the stretch by `origin`, `inn::spots::WAY_OUT` on the inn's ground floor: the arrival cell and the one inside it, and `inn::spots::ENTRANCE`, the door's cell).
- `src/inn_glints/place.rs`: `Glints` (the quads lying, by cell), `place_glints` (laid and taken away only when `CurrentDungeon` changes, put back when `HallBend` or `DrawnGround` does), `show_glints` (the inn's way out only while its cell is in sight, `dungeon_map::Shown`, checked when sight changes), `remove_glints`.
- `assets/shaders/mica.wesl`: the flecks: the quad's UVs in an 8 × 8 grid (12 before the flecks were doubled in size), each square hashed to nothing or one thin lopsided diamond (offset, size, turn, a tilted face); almost invisible at rest, a short flash every few seconds at its own moment by `globals.time` (none with Reduce Motion), and a shimmer when the tilted face turns a light towards the view; a golden tile under them fading at the quad's edges.

## Public API

- `InnGlintsPlugin`. Nothing else.

## Depends on

- `common`: `CurrentDungeon`, `HallBend`, `DrawnGround`, `Preferences` (`graphics.reduce_motion`), `GameView`.
- `dungeon_map`: `CELL_SIZE`, `Shown`. `view3d`: `View3dSystems::Place`.
- `shared`: `hall::inn_way`, `inn::spots::WAY_OUT`, `inn::spots::ENTRANCE`, `inn::GROUND`.

## Notes

- Colours blend in linear space, so over the Hall's black even a tiny alpha shows: a pale pane's 0.03 was a grey square; the golden tile is meant to show, slightly (owner, 2026-12-09).
- The uniform is a whole `vec4` (WebGL 2's 16 bytes).
