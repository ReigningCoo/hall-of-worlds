# Radiance cascades plan

The owner's decisions and the PR list (2026-12-18). PR 1 (this plan), PR 2 (the prototype, `client: radiance`), PR 3 (walls and furniture by direction), PR 4 (tokens and creature models) and PR 5 (daylight and glowing surfaces) are built; 6 and 7 are not.

## Sources

- Alexander Sannikov, "Rendering Path of Exile 2", ExileCon 2023 (YouTube `TrHHTQqmAaM`), chapter 12, global illumination.
- Alexander Sannikov, "Radiance Cascades: A Novel Approach to Calculating Global Illumination [WIP]" (36 pp., read 2026-12-18 from the owner's Drive). Equation and figure numbers below are the paper's.

## Context

Today the dungeon view is lit by `LightGrid` (`client: dungeon_map`): one value per cell, blocked by `Sight`, baked into vertex colours under unlit materials. Tokens get plain `PointLight`s. Our levels are flat cell grids seen from above with walls, so light worked out in 2D over the level's floor plane fits them closely: soft shadows, light bending round door frames, coloured light bleeding off lit surfaces.

## The technique

Radiance cascades are a hierarchy of light probes over the scene.

- **Cascade 0** has many probes close together, each casting a few short rays. **Each cascade after it** has probes twice as far apart (half as many per axis), each with more rays reaching further. Cascade 0 is the costly one; the total stays bounded and doesn't depend on the scene: the same for 2 lights or 1,000.
- **Why it works (the penumbra condition):** near a probe light changes fast with position but slowly with direction; far away, the reverse. So probe spacing may grow with distance while the angle between rays must shrink (`Δp ~ D`, `Δω ~ 1/D`).
- **Radiance intervals:** each ray of cascade i covers only its own distance range `[a, b]` (starting and lengths doubling per cascade, `t_i ~ 2^i`). It stores the light found there (RGB) and a transparency `β` (alpha: 1 if nothing blocked the segment).
- **Merging (eq. 11/13):** `L[a,c] = L[a,b] + β[a,b]·L[b,c]` and `β[a,c] = β[a,b]·β[b,c]`, ordinary front-to-back blending. To merge cascade i+1 into i: interpolate i+1's probes bilinearly to each probe of i, average the i+1 directions inside each direction of i, and blend under i's interval. Merging from the top cascade down to 0 gives every fine probe as many directions as the coarsest. Diffuse light is then the sum of cascade 0's directions.
- **Scaling:** the paper's rule is ×2 rays per cascade (spacing ×2, interval ×2, angle ÷2); in 2D every cascade then takes half the memory of the one below, all of them 2 × cascade 0. His Radiant 2d demo used ×4 rays per cascade instead, each cascade costing as much as cascade 0, and found it "seemingly produced a higher quality:cost ratio". The prototype tries both.
- **Layout (fig. 7):** one atlas texture holds every cascade, each a block of probes, each probe a tile of its directions' texels. In a fragment shader each output pixel is one (probe, direction) pair.
- **Interval extension (eq. 16),** suiting world-space grids: march only a short piece of an interval, then double it k times by shifting and merging the cascade with itself (`L[a,a+2x](p) = L[a,a+x](p) + β·L[a,a+x](p + xω)`). Each doubling is O(1), so the long top cascades become cheap.
- **Raymarching:** any way of answering a ray segment works. Plain marching through an occluder texture to begin with; a distance field built in fragment passes by jump flooding would let rays skip open floor, if marching is slow.
- **Emissive surfaces** are lights at no extra cost: whatever the scene texture marks as glowing gives light.
- **Tuning:** cascade 0's spacing, ray count and interval length decide quality and cost and "can take some fiddling". Too long an interval shows as disconnected rings of light that join up as it shortens (fig. 14). Too small a light or too sharp a shadow goes soft, like an area light, never noisy.
- **Cost:** Radiant 2d takes about 12 ms per pixel (30 ms at higher fidelity) on an RTX 3060, so we work at a few probes a cell, not per pixel. PoE 2 runs in screen space in about 1 ms (3 ms on a GTX 1050). Sannikov said a world-space version suits most games better than PoE's screen space.
- **Bounces:** the paper builds each frame from scratch and doesn't cover several bounces. Feeding last frame's light back into the scene (surface colour × light, added to emission) is our own addition, in keeping with radiosity (eq. 2: apply it again for each bounce): about one bounce a frame, building up over a few frames.
- **Specular** is possible later, as a cone towards the reflection from single cascades' intervals: wet floors, water sheen.
- **Not in the paper:** the artefact fixes discussed since (ringing, leaking between intervals, the "bilinear fix" when merging). If they are needed, look for community write-ups of 2D radiance cascades.

## Owner's decisions (2026-12-18)

- **World-space 2D cascades over the level's floor plane,** not screen space.
- **Purely visual.** `LightGrid`, `Sight` and every game rule about light and sight stay as they are; the cell light's drawing went in PR 7.
- **Everywhere if possible:** fragment passes only, no compute and no storage buffers or textures, so the WebGL 2 rules (`xtask/src/webgl/`) hold. The owner tests in the browser to decide on performance, so for this plan browser checks are part of the work (an exception to "develop on native").
- **Bounces from the start.**
- **Steps:** this plan doc first, then a prototype PR to judge the look before the rest.
- **Radiance only (2026-12-19,** after playing with the prototype**):** radiance is to become the only look, and the cell shading (the light baked into vertex colours) goes. Graphics › Lighting changes from Cells / Radiance to a quality setting: Low, Medium, High and perhaps Ultra (built in PR 7: Low, Medium and High). `LightGrid` and the light rules stay; only their drawing goes.

## How it sits on the current lighting

- **Cell light (`LightGrid`)** keeps working out light per cell for the rules; since PR 7 it is no longer drawn.
- **The sight mask** (`sight_lines`): `place_mask` already keeps a top-down orthographic `MaskCamera` over the floor the camera shows, cut to the level, and `WallMap` holds the bars of walls and closed doors. The radiance scene uses the same area (through a small `pub` resource from `sight_lines`) and the same bars as occluders.
- **Floors** read the light texture through `SightMask` and `sight_mask.wesl` at their world position (the mask's own mapping, `world_shift` included), in place of the vertex light. Memory stays sepia as now.
- **Walls, doors, furniture** take cascade 0's light towards their face's normal since PR 3; **creature models and bags** take it by direction in their own shader since PR 4, the `PointLight`s left for ammunition and shots.
- **Lights:** `LightSource`s (lanterns, darkvision aside), `FixedLights` (glowing fungi, lava rims), `SpellLights`, campfires and hearth fires; and `daylight::Spill` and `OutsideLight` for light from outside (PR 5).
- **The relief shading** (`KEY_LIGHT`, normal maps) still multiplies whatever light a surface gets.
- **WebGL 2:** targets `Rgba16Float` (emission and occlusion, cascades, light) and `Rgba8UnormSrgb` (surface colour); uniforms a multiple of 16 bytes; made with `Image::new_target_texture` so the check sees them.

## PR split (7)

1. **This plan** (`docs/context/radiance-cascades.md`, CLAUDE.md's row, the decisions entry).
2. **Prototype:** a client module `radiance` (`RadiancePlugin`, context file `docs/context/client/radiance.md`).
   - **Scene:** a top-down orthographic camera over the sight mask's area, drawing walls and closed doors (`WallMap`'s bars) as occluders and `LightSource`s as emissive discs, into `Rgba16Float` (emission and occlusion) and `Rgba8UnormSrgb` (surface colour, the floor's for now).
   - **Cascades:** one camera per cascade, top cascade down to 0, each a full-screen quad with a fragment-only `Material`, laid out as an atlas; about 4 rays a probe at cascade 0, probe spacing ×2 a cascade, rays ×4 (and ×2 to compare), about 5 cascades, a few probes a cell. A gather pass sums cascade 0 into a light texture.
   - **Bounces:** surface colour × last frame's light, added to the emission.
   - **Floors** lit from it through `SightMask` and `sight_mask.wesl`.
   - **Setting:** Graphics › Lighting: Cells (default) or Radiance; its cameras off on Cells.
   - **Debug:** `client.radiance` (on and off, the scene, a cascade or the light shown full-screen); a `ViewStats` line with the sizes and time.
   - **Checks:** natively, and in the browser through `trunk build` and the server's `HOW_WEB=dist`; screenshots of a dark cave room and a lit tavern on both settings, and frame times.
3. **Walls, doors and furniture lit by direction:** the cascades' light towards each face's normal.
4. **Tokens and creature models** sampled from it, in place of their `PointLight`s.
5. **Emissive surfaces:** lava, glowing fungi, campfires and hearths, spell lights, and windows and light from outside spilling in (`daylight::Spill`). Built: the sky as scene pixels, lava as areas, lit town windows.
6. **Tuning** (built): bounce strength, memory and sepia, other floors, the Hall's bend, Reduce Motion; interval extension and a jump-flood distance field if the numbers ask for them.
7. **Radiance only** (built): the cell drawing removed, and Lighting replaced by quality levels setting the scene's resolution (256² to 512²), the number of cascades, rays per cascade (×2 or ×4), bounces on or off, and the distance field.
   - Low is the fallback for phones and weak browsers, so it must run wherever the game runs.
   - Memory's sepia, the other floors and the Hall need an answer that doesn't use the cell light.
   - Needs PRs 3 to 5 in, and browser and phone numbers showing Low is cheap enough. Updates the players' docs (Graphics settings).

Needs: each PR the one before; 3, 4 and 5 could go in any order once 2 has merged.

## What the prototype found (PR 2)

- **Built as planned**, plus a jump-flood distance field from the start (9 passes at 512²) and the fixed lights (candles, sconces, fungi, lava, spells) as discs; 19 cameras in all. Floors, ground and roads read the light; walls and models keep the cell light. Light from outside isn't in (PR 5), so daylit places are dark on Radiance; off in the Hall.
- **Light strength:** a small disc lights only about r / (π d) of rays, so its colour is scaled by π × radius ÷ disc size, giving `strength` of its colour at its `LightSource` reach; 0.25 matches Cells' overall level in a tavern with warmer pools round the lights.
- **×4 or ×2:** ×4 is smoother; ×2 shows blotchy streaks at under half the cost. ×4 stays the default.
- **GPU time, native** (laptop, i9-13905H's discrete card, tavern at night, all radiance passes summed, varying a lot run to run): ×4 128² 1.5 ms, 256² 1.0 to 2.6 ms, 512² 4.0 ms; ×2 0.7, 1.1 and 2.1 ms; zoomed out 0.55 ms at 256² ×4. The frame stayed at 33.33 ms either way: the dev copy was held at 30 fps even on Unlimited and full screen, cause not found.
- **Browser** (2026-12-18, after the `textureNumLevels` fix): the release web build (`trunk build --release --cargo-profile web`) draws the Way Inn on both settings with no shader error, in the Claude app's browser pane (Chromium, ANGLE on D3D11, the laptop's Intel Iris Xe, canvas 1536 × 1152, 256² ×4). The pane was occluded, so the browser held it at 1 frame a second; each frame's own work was timed instead (the game's frame callback between two `gl.finish()`s, about 40 frames each): Cells median 18.7 ms (11.4 to 25.6), Radiance 19.7 ms (12.6 to 34.7), so about 1 ms more and a ceiling of about 50 fps either way on that GPU. Real frame rates still want a visible window.
- **Missiles in flight** light their way (`dungeon_map::MovingGlows`), which the cell light never did.
- **Bounces** only off walls: a floor seen from above doesn't light another floor in 2D. One floor and one wall colour for now.
- Diagonal streaks from cascade 0's 4 rays show faintly on open floor; worth the "bilinear fix" or more rays in PR 6.
- **Fixed after the prototype** (owner's bug report, 2026-12-18): lights and shadows lagged a frame or two as the camera moved (radiance now runs after `dungeon_map::MaskPlaced`, and bounces read last frame's light at the same world place), and town streets went black (floors keep the cell light's outside part and add radiance's over it, until PR 5 brings daylight in; PR 5 then drops `keep_outdoor`).

## What PR 3 found (walls and furniture by direction)

- **Read straight from cascade 0's atlas** in `sight_mask.wesl`, no new pass: the four probes round a point a probe's spacing in front of the face, each probe's directions weighted by their cosine with the face's normal and divided by the weights' sum (so even light reads as itself), then the gather's gain and least light. At 4 rays a probe that is 2 directions a face, each the average of its sector above; enough for a wall's whole front half. The atlas stays an `Rgba16Float` render target and is read with `textureLoad`, so nothing new for WebGL 2.
- **Which faces:** floors, ground, roads, furniture, `WallBlend` and the towns' atlas on every face (up by the light where they are, upright by direction); walls, doors, frames, buildings' and sites' walls on upright faces only, their tops keeping the cell light, as inside a wall bar there is no light to read. Roofs, liquids, holes and mill sails keep the cell light.
- **Tint:** adding lamp light to a vertex colour that holds tint × light washed furniture pale, and dividing by one brightness number tinted lamp light with the moon's blue. So on Radiance the lit faces' vertex colours keep only their tint and shading, and the outside's part of the cell light (what `keep_outdoor` kept) comes as a picture of grid corners, `Rgba32Float`, read with `textureLoad` and blended as the vertices were. PR 5 can replace that picture with radiance's own daylight, and PR 7 build vertex colours as tint alone.
- **Look:** booths' and benches' sides facing a fire or the room light up, walls facing away from lava darken, the north wall of a cave shades along its length; towns at night unchanged (no lamps outdoors yet).
- **Cost:** none measurable. Native, laptop RTX 4060, 256² ×4, 5 cascades, the dev copy held at 33.33 ms a frame either way; the GPU sum of the radiance passes and the main pass 3.0 to 4.4 ms before and 2.8 to 4.0 ms after (tavern at night, cave, town; noisy run to run).
- **Left:** wall tops and roofs still take the cell light (PR 7 needs an answer); token models (PR 4); the light picture's outside part (PR 5).

## What PR 4 found (tokens and creature models)

- **In the material's shader, not a sample per entity:** `common::ModelMaterial` (every creature model's piece, and the bags, casks and logs on the ground through `lit_material`) has its own fragment shader, `model_light.wesl`. On Radiance it skips Bevy's lights and colours each fragment by radiance's light where it stands, mixed towards cascade 0 read a probe's spacing in front of it by its normal's level part, over the outdoor picture read the same way, then a soft key-light shading (0.7 to 1.1) so a model keeps its shape in flat light. So a model is lit on the side facing a lamp, as walls are, and per pixel, never a frame behind.
- **One small picture for the mapping:** the many model materials change only when radiance turns on or off (or one is made); the mask's area, the outdoor picture's place, the tile, gain and least light go in a 4 × 1 `Rgba32Float` picture (the fourth texel what the sun's shadows take: shadows plan PR 4) (`radiance_floors/models.rs`'s `ModelPlace`) changed in place, as the outdoor picture is. A sampled picture, so nothing new for WebGL 2; the uniform is 16 bytes.
- **Kept:** outlines (hulls, their own material) and the hit flash (it swaps the material) unchanged; on Cells nothing changes, the `PointLight`s and ambient still light models; on Radiance they still light ammunition lying and shots in flight. The reading functions are copies of `sight_mask.wesl`'s, so PR 5 changes both `outdoor_at`s.
- **Look:** patrons in the tavern at night as bright as the floor under them and warm from the fires, where they were near black; cave mobs lit by lava on the near side.
- **Cost:** none in frame time. Native, laptop RTX 4060, 256² ×4, 5 cascades: 33.33 ms a frame before and after (the 30 fps cap); the GPU's main opaque pass 0.2 to 2.0 ms either side, noisy run to run (tavern 0.8 before, 2.0 after; cave 0.4 before, 0.2 after).

## What PR 5 found (daylight and glowing surfaces)

- **The sky as a third kind of scene pixel:** cells under the sky (`dungeon_map::Daylight::under_sky`: all of a town, as the cell light had it; elsewhere `daylight::under_sky`) are drawn into the scene at alpha 0.25, neither open nor blocking. A ray that starts under a roof stops at the first sky pixel and takes the sky's colour; one that starts under the sky ignores sky pixels, so it still finds lamps and lit windows; cascade 0 adds the sky's colour directly to every ray of a probe under it. So daylight comes through windows (now openings in the scene, not wall bars), doorways and skylights with soft edges and colour, and nothing is lit twice.
- **Bounce takes the sky off** beside walls under the sky before giving light back, else every sunlit wall glowed into the room behind it.
- **Composition:** `with_ambient(L) = min(0.1 + 0.9·L, max(1, 0.1 + 0.9·sky))` in both shaders replaces `over_outdoor`; the `OutdoorPicture` (`Rgba32Float`) and binding are gone, and models' place picture carries the sky's colour instead.
- **Glowing areas:** lava is whole glowing cells (`GlowingCells`, × 1.2) on Radiance instead of discs at its rim; the cell light keeps its rim lights. Fungi, candles, campfires and spells stay discs (small already).
- **Lit town windows at night** build on `daylight::TownLights` (buildings whose lights are on after dusk, staggered by a hash): each lit building's blind windows become a warm disc (reach 3) 0.6 of a cell out of the wall along `window_faces`, in `Daylight`'s glows with stairs open to the sky. The cell light's window glow stays for Cells.
- **Known approximation:** a probe outside whose long ray passes through a building and out again can pick up the sky twice in the higher cascades; not seen in the shots.

## What PR 6 found (tuning)

- **Probes pinned to the world** (owner's addition): `dungeon_map::ProbeGrid` covers the mask's area (left as it was) with probes at a fixed spacing, 4 a cell, its corner snapped to a multiple of the top cascade's spacing from the level's origin, so every cascade's probes sit on the same world places as the camera zooms and the mask moves. Counts follow the area, rounded up to 32 (so they change rarely), capped at 256 each way by doubling the spacing (zoomed far out: 8 a cell → 2). The scene follows at 2 pixels a probe, so walls and lights land on the same pixels too. Before, 256² probes stretched over whatever the mask covered, so zooming or the mask jumping slid every probe and the light shimmered; before and after shots were taken close, far and turning through yaw 25 to 70 (the mask jumping) in a lava cave, a tavern, a town and a castle; light no longer moves with the probes, only with the scene. Built without the cell light.
- **Resizing render targets:** a `Material2d`'s bind group is made again only when the material changes, so a picture resized under an unchanged material (the seed and jump flood's) stays bound to the old texture, and the distance field went empty. `radiance/rebind.rs` marks every pass's material changed after a resize; `Assets::get_mut` reports a change only once its guard is used mutably, so a bare `get_mut` does nothing. Models' materials are set again on a resize the same way.
- **GPU time** (laptop RTX 4060, all radiance passes and the main pass summed, 6 samples, the clock jumping between two levels so the lower is given): lava cave 2.24 ms close and 2.16 far before, 1.24 and 1.85 after; town 3.12 and 3.04 before, 1.54 and 1.84 after. Fewer probes close up (224 × 160 against 256²) and a scene of 448 × 320 against 512². The frame stays at the 33.33 ms cap either way.
- **Bounce by each surface's own colour:** walls are drawn into the albedo with a colour a cell, their surface's (a rampart's, the building's walls beside them, else plain walls) from its texture's average (`radiance_floors::SurfaceColours`, the smallest mip); floors' colour is never read (bounces are from walls only). Built without the cell light.
- **Flicker:** lights' discs were drawn as hard-edged meshes, so a moving light (missiles, a carried lantern) jumped a scene pixel at a time; they are now soft-edged quads covering each pixel by its share (`DiscMaterial`), and pinned probes stop the rest. Temporal smoothing for Reduce Motion wasn't needed in the shots and wasn't built.
- **Memory, sepia and other floors:** both already work without the cell light (memory's sepia is a flat `MEMORY_SHADE`; other floors take an even outside light), so they keep it in PR 7 as they are.
- **The Hall's bend:** left off. The Hall is evenly lit with no lights or walls to cast shadows, and its bend would need the scene bent too; nothing to gain.
- **Ringing and leaks between intervals, the "bilinear fix":** the paper's fix (Osborne and Sannikov, https://arxiv.org/abs/2408.14425; also https://tlegoc.github.io/blogs/radiance-cascade) merges each ray with its own ray of each of the 4 upper probes, then blends those by the bilinear weights, instead of blending the upper probes first; it removes ringing round small occluders at 4× the rays of every cascade but the top. Not built: no ringing shows in the shots at 4 probes a cell, and it would roughly double the cost. Worth it if PR 7's Low quality, with fewer probes a cell, shows rings.
- **Interval extension:** not needed; no gaps between cascades show.
- **Lit windows under a bright moon:** they look faint because the moon (about 0.6) already lights the street, and a window's light adds to it rather than standing out; `with_ambient`'s cap of 1 doesn't bind there. A softer cap with headroom (about 1.25) in both `with_ambient`s, or stronger window glows (`WINDOW_GLOW_REACH`, `WINDOW_LIGHT`), would answer it; not tuned, as no moonlit street with lit windows could be reached in a dev copy (the gate shut, the town unseen). Left for PR 7 or a follow-up.

## What PR 7 found (radiance only, quality levels)

- **The cell light is gone from drawing:** vertex colours carry only tints and shading; `LightGrid` is even (1, or the Hall's own light) and stays for the rules, `Sight` and fallbacks. Daylight's spill gave way to `daylight/open.rs` (which cells are under the sky); surfaces say what they take from radiance (`radiance_floors::Takes`: all of it, upright faces only, or the sky only, for roofs).
- **Levels** (`radiance/quality.rs`): Low 2 probes a cell, ×2 rays, 6 cascades, 48 even steps without the distance field, no bounce; Medium 4 a cell, ×4, 5 cascades, the distance field, bounce ½, at most 128 probes each way; High the same with 256. An Ultra of 6 a cell was tried and dropped: the scene's cap of 512² made it double its spacing, coarser than High.
- **8-bit Low:** without `Rgba16Float` render targets (found from the adapter in the main world, `FloatTargets`) every level falls back to Low with `Rgba8UnormSrgb` targets, no `Hdr`, and light packed as L/(L+1) (`shaders/radiance/packing.wesl`); it looks almost the same as float Low. `client.radiance floats=false` forces it for testing.
- **Bilinear fix:** not needed; Low shows no rings at 2 probes a cell.
- **Lit windows under a bright moon:** still not tuned (no moonlit street with lit windows reached in a dev copy); left as a follow-up.
- **Times** (laptop RTX 4060, decor scene at night, 1280 × 800): natively the radiance passes' GPU time is a median of 0.20 ms on Low, 0.29 on Medium, 0.49 on High, and 0.21 on 8-bit Low; in Chrome (WebGL 2 through ANGLE, float targets available) a frame's work on the page's side is a median of 10.4 ms on Low, 10.7 on Medium, 10.9 on High. Both are held at 30 fps by the window or pane, so frame times don't show the levels apart.
- **Defaults:** Low on phones, Medium elsewhere (the browser too); the presets set Low, Medium and High. Old saved Lighting choices (Cells, Radiance) load as the default.

## Moving lights breaking up (bugfix after PR 7)

- **The bug** (owner, 2026-12-19): moving lights (a Light spell, lanterns, others' lights, missiles) left blotchy rings on the ground as they moved. Their discs (a radius of 0.2 cells) were smaller than cascade 0's probe spacing (0.25 cells), so few rays caught them, and which ones changed as they moved: at one spot the pool of light nearly vanished, a cell on it broke into blotches.
- **Owner's choice:** larger discs first (one lighting path). Analytic direct light was rejected as a second path, and probes centred on the player as making the world shimmer.
- **Built:** `Tuning::disc_moving` (every `LightSource`, Darkvision's grey, missiles) and `disc_fixed` (`FixedGlows`, `Daylight`'s glows), both settable live through `client.radiance`. A disc's brightness goes as 1 / its radius (`discs::disc_gain`): in the 2D scene a ray meets a disc by its width, so a wider disc gives the same light round it, only softer.
- **The bilinear fix** (described under PR 6) is built as a switch, `Tuning::bilinear` (`client.radiance bilinear=true`), off by default.
- **Measured** (laptop RTX 4060, 1280 × 800, a Dev Area tavern's yard at night with a Light spell, radiance passes' GPU time, median of 15): Low 0.32 ms → 0.53 with the bilinear fix, Medium 0.22 → 0.60, High 0.32 → 0.61. At 0.2 the pool round the player differed wildly between two spots a cell apart; from 0.4 it holds, and 0.6 and 0.8 look alike in both, a soft, slightly square pool. The bilinear fix changed little that could be seen.
- **Not enough** (owner, after trying it): a large, almost moiré pattern stayed about 2 cells out at every size, 2.0 (twice the samples' density) almost worse. It comes from where cascades join, not the disc.
- **Direct light instead** (owner, 2026-12-19, reversing the earlier choice for moving lights only): moving lights leave the scene; cascade 0 adds each one's light by formula (1 / d, `strength` at its reach) to every probe with a clear line to it through the raw scene (walls and closed doors block, other lights' discs don't, so a Light spell's own fixed glow where it was cast doesn't shadow it), split between the two rays either side of the way to it. The coarser cascades never see moving lights, so nothing breaks up; floors, walls by direction, models and bounces read it from cascade 0 as before. At most the 16 nearest to the area's middle; any more stay discs. `client.radiance direct=false` gives the discs back to compare.
- **Measured** (the same laptop, a cave level below ground, one Light spell, median of 15): Low 0.20 ms with discs → 0.33 direct (0.61 with the bilinear fix too), Medium 0.27 → 0.30 (0.52), High 0.44 → 0.53 (0.89). Walking, the pool stays the same smooth shape frame to frame where discs showed a moving ring; walls facing the light are lit along their length.

## Open questions

- ~~Do float render targets work in every browser?~~ Where they don't, Low's 8-bit path is used (PR 7).
- Is one camera per pass cheap enough, or is one render-graph node running every pass needed?
- How far outside the view should lights count (the scene's margin round the mask's area)?
- ~~×2 or ×4 rays per cascade?~~ Both: Low ×2, Medium and High ×4 (PR 7).
- ~~Does Low still need `Rgba16Float` render targets?~~ No: the 8-bit path (PR 7).
- Readability: soft light blurs which cells count as lit for Sneak and sight. Is the Sneak eye enough, or should the edge be shown some other way?
- ~~What should the defaults be per platform?~~ Low on phones, Medium elsewhere (PR 7); worth checking on a real phone.

## Verification

`cargo xtask test` for each PR (the WebGL 2 check over every new shader and target). A dev copy with `HOW_DEBUG_TITLE=Dev:`, a scratch `HOW_DATA` and the debug API, screenshots on both settings and of the debug views; frame times natively and in the browser. `cargo xtask latest` for the owner.
