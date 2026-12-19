# radiance

Light worked out by 2D radiance cascades over the level's floor plane (radiance cascades plan PR 2, a prototype; `docs/context/radiance-cascades.md`). Purely visual: `LightGrid` and the rules are untouched. Floors and ground read its light where they are; walls, doors, frames and furniture's sides read cascade 0 towards their normal (PR 3); creatures' models and bags on the ground read it towards each fragment's normal through `common::ModelMaterial` (PR 4, set by `dungeon_map`'s `radiance_floors/models.rs`). Daylight, moonlight and the weather's tint come in from the sky over open ground, and lava, lit town windows and stairs open to the sky glow (PR 5). Probes are pinned to the world (PR 6): a fixed spacing a cell over `dungeon_map::ProbeGrid`, the scene's pixels 2 a probe, walls coloured by their own surface. Off unless Graphics › Lighting is Radiance (or `client.radiance force=on`).

## Files

- `src/radiance/mod.rs`: `RadiancePlugin`; the render layers and camera orders of every pass, `SCENE_PER_PROBE` (2 scene pixels a probe each way), `SCENE_PIXELS` (512, the most, which the jump flood's 9 jumps are for), `MAX_CASCADES` (8); systems in `GameView::Dungeon`, switched off on leaving it.
- `src/radiance/tuning.rs`: `Tuning` (cascade 0's probes a cell (4) and most each way (256), branching ×2 or ×4, cascades, cascade 0's interval in probe spacings, disc strength, gain, bounce, march steps, forced on or off, `Show`), and the sums: probes, rays, tile and atlas of cascade i from cascade 0's probes, interval `[a, b]` in units of cascade 0's; `ask_grid` hands the spacing, cap and cascades to `dungeon_map::GridAsk`.
- `src/radiance/targets.rs`: `Targets`, every render target (`Image::new_target_texture`: albedo `Rgba8UnormSrgb`, the rest `Rgba16Float`), all resized by `fit` when the tuning or the grid's probe counts change (the scene and jump flood to 2 pixels a probe).
- `src/radiance/rebind.rs`: `rebind`, marking every pass's material changed after `fit` resizes, as a bind group is only made again when its material changes (`Assets::get_mut` reports a change only when used mutably).
- `src/radiance/pass.rs`: one `Camera2d` and unit quad a pass (`pass_camera`, `spawn_one`), `RadianceCamera`, `CascadePass`; spawns them all in order.
- `src/radiance/scene.rs`: the scene and albedo cameras over `dungeon_map::ProbeGrid` (world x, −z), the floor quad; `place_scene`.
- `src/radiance/walls.rs`: one mesh of walls' and closed doors' bars (`dungeon_map`'s wall bars), black with alpha 1 in the scene, and a copy with a vertex colour a cell in the albedo: the wall's own surface's colour (`dungeon_map::SurfaceColours::wall_at`, its texture's average), `WALL_COLOUR` until known; `rebuild_walls` on a new level, origin or colours.
- `src/radiance/areas.rs`: one mesh of areas in the scene (PR 5): cells under the sky (`dungeon_map::Daylight::under_sky`, rows joined into runs) at alpha `SKY_ALPHA` (0.25, no light of their own), and each of `dungeon_map::GlowingCells` (lava) as a whole glowing cell (`GLOW_STRENGTH`, blocking); `AreaMaterial` (`area.wesl`) gives vertex colours as they are; `rebuild_areas` on a new level, origin, sky kind or glowing cells.
- `src/radiance/disc_material.rs`: `DiscMaterial` (`disc.wesl`): a disc covering pixels by how much of each it covers, so a light moving less than a scene pixel moves its light smoothly instead of snapping (PR 6's flicker).
- `src/radiance/discs.rs`: an emissive disc (`DiscMaterial` on a square) for each `LightSource`, each `dungeon_map::FixedGlows` light (candles, fungi, spells' Light), each of `Daylight`'s glows (lit town windows 0.6 of a cell out of their wall, stairs open to the sky in its colour) and each missile in flight (`MovingGlows`, a reach of 3 cells), pooled; a disc's colour is scaled so its light is `strength` of it at its reach.
- `src/radiance/bounce.rs`: the scene with walls given back albedo × last frame's light beside them × bounce (the "scene" target the cascades march); `BounceParams` carries the area drawn now and the one last frame's light was made over (the area a frame before), so it is read at the same world place, dark outside it; beside a wall under the sky it takes the sky's light off first, so sunlit walls don't glow into rooms.
- `src/radiance/jump_flood.rs`: the seed pass and 9 jump flood passes (256 … 1) into a nearest-blocker field, so rays skip open floor.
- `src/radiance/cascades.rs`: `CascadeMaterial` and its params per cascade (with `first` and the sky's colour), top down; `tune` (again when `Daylight` changes).
- `src/radiance/light.rs`: the gather into the light texture (one texel a cascade 0 probe, × gain, at least Brightness's least light); `tune`.
- `src/radiance/setting.rs`: `follow_setting` (cameras active, `common::RadianceLight` with `RadianceLit`: the light, cascade 0's atlas, its tile, the gain and the least light, so surfaces can read directions as the gather would), `switch_off`, `drawing`.
- `src/radiance/show.rs`: a full-window debug view of one target, made only while asked for.
- `src/radiance/stats.rs`: the `ViewStats` line (probes, branching, cascades, smoothed frame time).
- `src/radiance/debug_api.rs`: `client.radiance`; `gpu_times.rs` (debug builds): Bevy's `RenderDiagnosticsPlugin` and the last frame's GPU time by pass.
- Shaders: `assets/shaders/radiance/` (`area`, `bounce`, `seed`, `jump`, `cascade`, `gather`, `show`).

## Public API

None: other modules read `common::RadianceLight` (`RadianceLit`); this module reads `dungeon_map::radiance_floors`' `ProbeGrid` (and asks for it through `GridAsk`), `SurfaceColours`, `FixedGlows`, `GlowingCells`, `Daylight` and `MovingGlows`, runs after its `MaskPlaced`, and adds its `Floors` plugin.

## Depends on

- `common`: `GraphicsPrefs::lighting`, `Preferences`' least light, `LightSource`, `SmoothPosition`, `CurrentDungeon`, `DrawOrigin`, `ViewStats`, `RadianceLight`, `GameView`.
- `dungeon_map`: `ProbeGrid` (the area and probes, `GridAsk`), `SurfaceColours`, `MaskPlaced` (every system runs after it), `FixedGlows`, `GlowingCells`, `Daylight` (the sky's colour, which cells are under it, its glows), `MovingGlows`, the wall bars.

## Used by

- `dungeon_map` (`radiance_floors.rs`): the lit surfaces' `SightMask` take `RadianceLight`'s light texture and cascade 0 (upright faces by direction).

## Notes

- Pass order (camera orders from −100): albedo, raw scene, bounce, seed, jumps, cascades from the top to 0, gather. Every pass is a `Camera2d` with `Hdr` (so values over 1 and alpha survive), no tonemapping, dither or MSAA, on its own render layer.
- Cascade i has `probes >> i` probes a side and `4·k^i` rays a probe (k the branching), one tile of directions a probe in its atlas; with ×4 every atlas is 2P × 2P. Its interval is `[l·(k^i − 1)/(k − 1), l·(k^{i+1} − 1)/(k − 1)]`, l cascade 0's interval in world units.
- Rays store RGB and β (alpha, 1 if nothing blocked) and merge `L[a,c] = L[a,b] + β·L[b,c]`, the four probes above interpolated bilinearly and their k directions within this one averaged.
- Bounce is from walls only: a 2D top-down floor doesn't light another floor, so the albedo's floor colour is never read. Walls take their own surface's colour.
- The scene's alpha: 0 open floor under a roof, 0.25 under the sky, over 0.5 blocks (walls, lights, glowing cells). A ray starting under a roof takes the sky's colour (β 0) where it first meets the sky, so daylight comes in through windows (openings in the scene), doorways and skylights; one starting under the sky passes over it, so lamps and lit windows still light the street; cascade 0 adds the sky's colour to every ray of a probe under it (a probe in a wall looks 2 texels each way). The distance field's seeds include sky beside roofed floor, so rays slow there.
- Surfaces add the least light and keep at most the brighter of 1 and the sky's: `min(0.1 + 0.9·L, max(1, 0.1 + 0.9·sky))` (`with_ambient` in `sight_mask.wesl` and `model_light.wesl`); the cell light's outdoor picture is gone. Off in the Hall.
- Upright faces read cascade 0 a probe's spacing in front of them (so the probes blended lie outside the wall), its 4 directions weighted by their cosine with the face's normal; cascade 0's directions each average the sectors above them, so the light towards a face is its whole front half.
- Probes are pinned to the world (PR 6): `dungeon_map::ProbeGrid` covers the mask's area with probes at a fixed spacing (4 a cell), its corner on a multiple of the top cascade's spacing from the level's origin, counts rounded up to 32 and capped (doubling the spacing past `most`), so zooming and the mask moving no longer shift probes and shimmer.
- Order: every system runs after `dungeon_map::MaskPlaced`, so the scene, the cascades and the floors' mapping move in the same frame (once they lagged a frame and lights and shadows jumped as the camera moved).
