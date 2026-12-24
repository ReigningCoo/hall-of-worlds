# Optimisations (tried, not adopted)

Findings worth revisiting later. Nothing here is in the code. Versions matter: re-measure if Bevy, Rust or the GPU driver change.

## Client memory (2026-10-28)

**Versions:** Bevy 0.20.0 (wgpu 30), Rust 1.99.1, Windows 11 (26200), NVIDIA GeForce RTX 4060 Laptop GPU, driver 617.42, Vulkan backend.

**Method:** start the client, wait 10 s, read memory with PowerShell (`WorkingSet64`, `PrivateMemorySize64`, and `WorkingSetPrivate`, which is what Task Manager's "Memory" column shows). Same terrain at position 0,0.

**Starting point:** debug build ~585 MB working set / ~1,065 MB private / 63 threads. Task Manager showed ~430 MB.

| Change | Effect (debug, working set) | Notes |
| --- | --- | --- |
| Explicit Bevy feature list instead of defaults | −30 MB | Drops ~16 plugins (audio, gamepads, glTF, scenes, animation, picking, gizmos, sprites, post-processing, ...). Needs care: e.g. PNG screenshots need the `png` feature, and the default `Tonemapping` needs `tonemapping_luts`. Feature list used: `std, multi_threaded, async_executor, bevy_log, bevy_asset, bevy_window, bevy_winit, x11, wayland, webgl2, bevy_render, bevy_core_pipeline, bevy_camera, bevy_light, bevy_pbr, bevy_mesh, bevy_image, bevy_shader, bevy_material, bevy_color, bevy_ui, bevy_ui_render, bevy_text, default_font, png`. |
| `TaskPoolOptions::with_num_threads(4)` | −30 MB, −17 threads | Bevy otherwise starts roughly one thread per core per pool. |
| One shadow cascade (`CascadeShadowConfigBuilder { num_cascades: 1, maximum_distance: CAMERA_DISTANCE * 2.0 }`) | −15 MB | No visible change: the camera distance is fixed. |
| Disable `PipelinedRenderingPlugin` (native only) | small | Not needed at the ~30 fps cap. `disable::<T>()` panics if the plugin isn't in the group, so gate it with `#[cfg(not(target_arch = "wasm32"))]`. |
| MSAA off | −10 MB | Not worth it: terrain detail shimmers. |
| wgpu validation off (`WGPU_VALIDATION=0`, `WGPU_DEBUG=0`) | none | |
| DirectX 12 (`WGPU_BACKEND=dx12`) | **+270 MB** | Stay on Vulkan. |
| Shadow map 1024 instead of 2048 | negligible | |

**All adopted together:** debug 519 MB, release 487 MB working set (950 MB private); Task Manager ~325 MB. That's roughly a 25% saving in Task Manager terms.

**Why not adopted:** the owner judged the saving not worth the extra upkeep (an explicit feature list has to be maintained as features are needed). Most remaining memory is the GPU driver and Bevy's render pipelines rather than game code.

**Easy wins if memory matters later:** the thread count and single shadow cascade are a few lines each with no feature-list upkeep (together ~45 MB).

## 2026-11-02: Keeping item pictures on disk

Planned so that pictures need not be drawn again each time the game starts. Measured on the owner's laptop, in the native debug build, with Item Pictures asking for 147 pictures at once: 1.56 s until the graphics card's programs had compiled, then 131 pictures in 3.2 s, about 40 a second, with the slowest frame 37.5 ms and most about 35 ms. The frame time with nothing drawing wasn't measured.

Not adopted. A full inventory is a few dozen pictures, so under a second once compiled, with each item's edge showing until then. The compile would mostly be saved only for the first look at an inventory, while a cache would need reading pictures back from the graphics card, a PNG library, file handling on another thread, clearing out old files and a version to raise when drawing changes, for native only. Worth another look if models get much more expensive, or if the wait on first opening an inventory is noticed.

Since then (2026-11-03) pictures are drawn a page at a time with a 2D edge (see `design/looks-sound.md`): 300 pictures take about 1.75 s rather than 6.8 s, and 40 about 0.57 s rather than 1.29 s, of which building the models is under a tenth. A cache would save even less now.

## 2026-11-28: Where the web client's start-up time goes

Measured for the "web start-up spread over frames" plan (PR 1 of 4), with the marks now kept in the code (`client: loading_screen`, `StartupMarks`, `window.howLoading.measured()`). Nothing was changed to save time yet.

**Versions:** Bevy 0.20.0, Rust 1.100.0, Windows 11 (26200), RTX 4060 Laptop GPU. Web: `trunk build --release --cargo-profile web` (wasm 79 MB before compression), served by the server on localhost, loaded in the app's built-in browser (Chromium) with the laptop's screen off, so the browser ran about one frame every 2 s: frame wall times are useless, but the game's update and drawing times inside them hold.

**Native (release, `--features bevy/trace_chrome`, a one-off trace not committed):** plugin builds 1.14 s, of which `RenderPlugin` 1.07 s (wgpu's Vulkan adapter and device, made at once natively); every other Bevy plugin 45 ms and all of the game's about 25 ms (`CommonPlugin` 5, `WorldMapPlugin` 4, `WidgetsPlugin` 2). `finish` and `cleanup` 3 ms. Window and first update from 1.18 s: `Startup` 31 ms (`item_art::samples::warm_up` 10, `ground::assets::make_assets` 8, `world_map::spawn_view` 6, `step_pad::spawn_pad` 4; the DOM screens are built later, `dom::build_documents` 8 + 3 ms in `PostUpdate`), the first update 169 ms in all. The first render 385 ms, nearly all `create_surfaces` (the swapchain, 307 ms); pipelines compile on other threads, out of the way. The update when welcomed takes 434 ms, 302 ms of it `world_map::update_terrain`. The embedded server starts on its own thread (`ServerPlugin` build 49 ms), out of the way.

**Web, per step (ms; first load of a new build / later loads):**

| Step | First | Later |
| --- | --- | --- |
| Download, compile | 600, 160 | 200–700, 80–240 |
| `main` to Bevy's plugins built | 950–1,010 | 700–770 |
| Game's plugins | 390 | 390–470 |
| `app.run` to `main` returning | 170–240 | 200–240 |
| Plugins' `finish` | 50–60 | 35–50 |
| `cleanup` to `Startup` (window, schedules) | 270–1,290 | 26–510 |
| `Startup` | 150–220 | 280–460 |
| Frame 0: update, drawing (4 pipelines) | 390, 230 | 740, 270 |
| Frame 1: update, drawing (13 pipelines) | 220, 4,500 | 410–420, 3,400–3,500 |
| Frames 2 and 3: drawing (1 and 3 pipelines) | 210, 440 | 270, 380–1,180 |

Bevy's plugins on the web, split by probes after some of them (temporary, not committed): to `InputPlugin` 200 (task pools, time, transforms, diagnostics, input), to `RenderPlugin` 130 (window, assets, winit, the renderer's build: its device comes later, out of `main`), to `CorePipelinePlugin` 150, text 60, UI rendering 30, to `PbrPlugin` 110, `AudioPlugin` 260, gizmos 40, the rest 60. The game's: `FontsPlugin` and `CommonPlugin` 250, `WidgetsPlugin` 75, about 30 each for `view3d`, `world_map`, `dungeon_map`, the other 50 plugins 200. Everything runs about 20 times slower than natively.

**What it means:**

- About 21 pipelines compile in frames 0 to 3, synchronously in WebGL, 4.5 to 5.5 s in all (about 270 ms each), on every load in this browser, not only the first: the GPU program cache didn't help here. Frame 1's 13 are the biggest single freeze (3.4 to 4.5 s). This is most of the time, and what PR 4 (and fewer pipelines while loading) should go after.
- `main` (1.1 to 1.4 s) is many small pieces, none over 260 ms (`AudioPlugin`, then `FontsPlugin` + `CommonPlugin`): PR 2 can yield between groups of about 100–250 ms.
- `Startup` is 150 to 460 ms, with the DOM screens built in frame 0's update (740 ms on later loads): PR 3's target is about 0.5 to 1 s across frame 0, smaller than thought.
- The first load of a new build costs more before `Startup` (up to 1.3 s) and in frame 1 (about 1 s): that looks like the browser compiling wasm functions lazily on first call, with no code cache yet. A cold load in Chrome with the screen on is still to be measured.

**After web start-up PR 4 (pipelines; adopted):** the first frames' pipelines were the view camera drawing the 3D scene behind the opaque loading screen and startup menu (the world map's meshes, the player's token and model with its three outline hulls, the dungeon's parts: 6 mesh pipelines), the camera's own interface and screen passes (UI, post-processing, tonemapping, blit), and then the item-art warm-up's 25 pictures asked for on `Startup` (the pages' edge and copy passes and every look's materials at once, 6 to 9 pipelines). Found on native by logging each new pipeline's label and shaders per frame (temporary, not committed). Now the camera draws no models until welcomed (`view3d::scene_shown`) and the warm-up asks for one look at a time once past `Starting`, a coin first (`item_art::warm_up`). Native, render pipelines (compute left out, as WebGL has none): frame 1 from 11 to 5, the warm-up at most 3 in a frame (from 6 to 9), the scene's 14 once welcomed, behind the game's own loading screen's settling frames, not the page's. Web, same browser as above (hidden pane, about a frame a second, so wall times again useless), two loads with the 5 told frames, one more with the told frames sorted by work: no loading frame's drawing over 242 ms (frame 0, 1 pipeline), frame 1 63–77 ms with 6, the warm-up's frames 53–68 ms with 1 or 2, every other frame under 15 ms; first render to the page screen's removal 1.2–2.0 s (was frames 1 to 3: 3.8–5.7 s of drawing). Each pipeline now took about 10–35 ms rather than 270: the scene's PBR and outline shaders were the dear ones, and they now compile on welcome, which this browser's frame log (the first 120 frames) didn't reach. Bevy 0.20's `PipelineCache` makes every waiting pipeline in one `process_queue` (its waiting set is private), so pipelines can only be spread by asking for them in fewer at a time, as here. Still to see: a cold load in Chrome with the screen on (`howLoading.measured()`), and how long the welcome frame holds the game's screen there.

**After web start-up PR 3 (plugins built in steps; adopted):** `main` hands its plugins to `loading_screen::build_in_steps`, which on the web adds them in 12 steps (Bevy's `DefaultPlugins` in 6 pieces, the game's in 6) from a `spawn_local` task, waiting a `setTimeout(0)` between steps, then `App::run`. `RenderPlugin`'s adapter task now runs during the breaks, before the window exists, so the page's canvas is lent to it first (`page_canvas.rs`). Same browser as above (hidden pane), release web build, each measured in turn with the other served by the same server; first load of each build left out (master 2.9 s from `main` to `Startup`, mostly the renderer's wait; this branch 0.7 s):

| | `master` (4 loads) | Steps (6 loads) |
| --- | --- | --- |
| Longest task from `main` to `Startup` | 448–890 ms (all of `main`) | 63–243 ms (`AudioPlugin`'s step; every other step under 150) |
| Steps' work added up | 440–510 ms | 378–936 ms |
| `main` to `how-startup-start` | 475–934 ms | 564–1,304 ms |
| `main` to the page's screen removed | 3.4–4.0 s | 3.1–4.7 s |

The breaks cost about 10–25 ms each in this browser (12 of them, plus the renderer's adapter and device now made between them rather than after `App::run`); loads vary more than that difference, so the total is about the same. Still to see: the owner's cold load in Chrome with the screen on, that "Starting..." shows and the stripe keeps moving.

**Unthrottled, after PRs 2 and 3 (master f989c036):** the same release web build with a temporary change (not committed) logging 5,000 frames and telling the 10 longest, loaded in the app's built-in browser with the pane visible, so frames weren't throttled. Frame times are wall / drawing, ms:

| Load | Page screen gone after first render | Worst warm-up frame (startup menu) | Entering the game (Play to welcome) |
| --- | --- | --- | --- |
| First load of the build (cold shader cache) | 1,525 | 7,164 / 6,192 and 6,592 / 5,645 (2 pipelines each) | 16,879 / 16,026 (13 pipelines), then 4,958 / 4,437 (8) |
| Reload (warm) | 1,398 | 1,109 / 356 (2 pipelines) | (a new character, cold: as above) |
| Reload again (warm) | about the same | 1,006 / 152 | 3,006 / 1,294 (13), then 2,006 / 329 (10) |

Frame 0 was still 1.7–2.4 s (update 840–940, drawing 550–940, 1 pipeline): the screens built on `Startup`, PR 4's target. With a warm cache every loading frame draws in under 1 s, the warm-up's in 150–360 ms, and entering the game takes about 5 s. With a cold shader cache (a new build, or a browser that has never run it) the PBR shaders are very slow to compile, about 3 s a pipeline for the item pictures and 1.2 s for the scene's, each once: PR 2 moved them, so the item pictures' now freeze the startup menu for about 6 s twice and the scene's freeze "Connecting..." for about 21 s after Play (before, about 13 of them froze the page's screen in frame 1). Possible follow-ups, the owner's choice: the warm-up after Play (behind "Connecting..."), the item pictures drawn with the scene's shader set-up so they share programs, or `KHR_parallel_shader_compile` (wgpu's WebGL backend doesn't seem to use it).

**After web start-up PR 4 (screens built a few a frame; adopted):** every document spawned on `Startup` but the loading screen waits (`dom::BuildLater`) and is built in the order spawned from frame 1, one a frame at first, doubling after frames whose own work was quick and halving after slow ones (`dom/later.rs`; the work from `First` to `Last`, not wall time: going by wall time, a hidden page at a frame a second built one a second and stayed on `Starting` for 32 s); changes by id to one not yet built wait for it; `Starting` lasts until none wait, with the startup menu hidden meanwhile. 32 documents wait. Native release, startup menu, update time from `First` to `Last` (temporary timing, not committed), two runs each:

| Frame | Before (all at once) | After |
| --- | --- | --- |
| 0 | 98–100 ms | 81 ms |
| 1 | 41 ms | 12–14 ms |
| 2 | 28–30 ms | 7–8 ms |
| 3 to 8 | 4–8 ms | 5–31 ms (16 documents a frame once quick) |
| `Connecting` from | frame 3 (0.60 s) | frame 9–10 (0.83 s) |

So about 65 ms of building leaves frames 0 to 2, at the cost of the startup menu coming about 0.2 s later natively (frames are cheap there; in a browser each frame builds one or two). At the web's 10–20 times, about 0.7–1.3 s out of the first three frames. What is left of frame 0 is mostly something else: Bevy building the `Update` schedule's graph on its first run, measured natively by initialising the schedules in `PreStartup` (temporary): `Update` 59 ms, `PostUpdate` 11, `PreUpdate` 5, after which frame 0's update was 20 ms. That is probably most of the web's 840–940 ms frame 0 update; a possible follow-up is initialising the schedules in a step of their own (`loading_screen::build_in_steps`) before the first frame.

Web, release build, the app's built-in browser with the pane hidden (a frame every 1–2 s, so wall times useless; the game's own work in a frame holds), five loads over two builds: frame 0's update 424–1,153 ms (master unthrottled 840–940; PR 1's loads 390–740), and no other loading frame's update over 33 ms (master's frame 1: 220–420); `Starting` over by frame 7. The loads vary too much in this browser to put a figure on frame 0; most of what is left there is the schedules' build above. Still to see: the owner's cold load in Chrome with the screen on.

**After web start-up PR 5 (warm-up after Play; adopted):** the item pictures' warm-up (`item_art/warm_up.rs`) waits for `common::Session` to be playing, so it runs behind "Connecting..." once Play (or Characters) is pressed, never at the startup menu; still one look at a time. Web, release build (master 97ec0785 plus this), the app's built-in browser with the screen on, timed from the page's long tasks (over 50 ms; `PerformanceObserver`, unaffected by the pane being throttled), two loads:

| | Before (master f989c036, unthrottled table above) | After |
| --- | --- | --- |
| Startup menu, warm cache | warm-up frames 1,109 / 356 and 1,006 / 152 ms | no task over 75 ms (one load), none over 50 ms for a minute (the other) |
| Startup menu, cold cache | 7,164 / 6,192 and 6,592 / 5,645 ms | none: the warm-up isn't run there |
| Characters pressed, warm (the warm-up) | (at the menu) | longest tasks 369, 242, 235 ms |
| Entering the game, warm | 3,006 / 1,294 (13 pipelines), then 2,006 / 329 | 2,046, 1,041 and 387 ms; 1,845, 570 and 307 ms |

A cold cache couldn't be had again: the built-in browser keeps its compiled programs on disk across builds and a closed pane while the shaders are unchanged. Cold, the item pictures' programs (about 3 s each) now come while "Connecting..." is up, beside the scene's, instead of freezing the menu.

## 2026-12-19: Vercidium's terrain tricks (YouTube 5zlfJW2VGLM)

The video "When Your Game Is Bad But Your Optimisation Is Genius" shows three ways to draw a voxel world's terrain more cheaply. The owner asked whether any would help here; the GPU had never been measured, so this measures first (measured 2026-12-21).

**Versions:** Bevy 0.20.0 (wgpu 30.0.1), Rust 1.100.0, Windows 11 (26200), NVIDIA GeForce RTX 4060 Laptop GPU, driver 621.47, Vulkan backend.

**Method:** the native dev build (optimised, with the debug API), window 1920 × 1080 at 150% (2880 × 1620 pixels drawn), Graphics: shadows High, View Distance Far, clouds and foliage on, Lighting High, Grass High, frame rate unlimited. GPU time per pass from Bevy's `RenderDiagnosticsPlugin` (which `client.radiance` already adds in debug builds; its `gpu_ms` is the last frame's), sampled 10 to 20 times a second apart and averaged; the terrain's share found by hiding its chunks and measuring again, grass's by `client.grass {force}`. Both were a temporary debug method, not kept. **Caveat:** the laptop's screen was off, so frames were held to about 3 a second and the GPU dropped its clock (210 to 435 MHz, P8/P5, read with `nvidia-smi`): the same view measured 2.4 ms of GPU time early on and about 27 ms later. Absolute times are only good to a factor of ten; each pass's **share** of the frame stayed steady, so the shares are the result. CPU frame times meant nothing for the same reason (the frame was waiting about 265 ms to be shown) and weren't recorded; the CPU's own costs on the world map are in `client/world_map.md`.

**The video's three ideas:**

- **Slimmer vertices:** texture coordinates worked out from the position, X and Z from the vertex's index rather than stored, normals packed into two 16-bit angles, triangle strips rather than lists: a few bytes a vertex instead of tens.
- **Batching:** every chunk in one multi-draw call, each draw reading its own place from a storage buffer by its draw id.
- **Sinking LOD rings:** far terrain drawn coarser in rings round the camera, each ring sunk a little so the seams between rings hide under the finer ring.

**Why batching and LOD don't fit:**

- Batching: Bevy already batches meshes sharing a material and draws GPU-driven natively (its `early_mesh_preprocessing` and `bin_unpacking` passes, under 0.1 ms at the higher clock). The web build is WebGL 2, which has no storage buffers or indirect draws, so the video's way can't run there at all.
- LOD: the world map is a small square window of land (400 × 400 grid points) seen from an orbit camera, never a horizon, so every chunk is about the same distance away; sites are small; the planet view is a globe of its own. There are no far rings to make coarser.

**What slimming would save on the world map's chunks** (`world_map/terrain/chunk.rs`, `build_chunk`): a chunk is 33 × 33 = 1,089 vertices and 6,144 indices. A vertex was 56 bytes (position f32 × 3, normal f32 × 3, colour f32 × 4, and two UV slots of vegetation f32 × 2 each) with `U32` indices: about 61 KB of vertices and 25 KB of indices, about 86 KB a chunk, about 15 MB for the 170 to 196 chunks of a Far window. `U16` indices are free (a chunk's points fit) and save 12 KB a chunk. Packing a vertex to about 16 bytes (height, packed normal, colour as bytes, vegetation as bytes, X and Z from the index) would need our own vertex shader on `TerrainMaterial` (the terrain uses the standard one so the UV slots reach the fragment shader) and its shadow prepass.

**Measured (shares of the GPU frame; ms at the higher clock in brackets where known):**

| View | GPU frame | What it went on |
| --- | --- | --- |
| World map, Far, starting zoom (furthest out), 196 chunks | (2.4 ms) | Terrain about 71–73% (1.73 of 2.41 ms; 19.6 of 27.5 ms later). The main opaque pass was 1.77 ms with terrain, 0.04 ms without; the shadow pass 0.1 ms either way (4% of the frame; hiding the terrain didn't change it). The cloud sheet at the cloud base (`sky/sheet.rs`) wasn't showing at first (a clear noon); on the next day's noon it was (valley fog in white patches), with the transparent pass 2.3–2.8 ms of about 22–27 ms (about 10%). |
| World map, Far, fully zoomed in | (3.0 ms) | Main opaque 2.4 ms with terrain, 0.03 ms without: the terrain fills more of the window, so costs more. |
| World map, Far, starting zoom, a quarter of the pixels (1440 × 810) | (1.5 ms) | Main opaque 1.09 ms (from 1.77): the terrain's cost is mostly per pixel. Fitting a + b × pixels, about 0.8 ms is per vertex and triangle and 0.9 ms per pixel at full size. |
| Town (Wyncote), Lighting High, 3,776 blades of grass | about 20–23 ms | Radiance about 37% (19 `main_opaque_pass_2d` passes 5.5 ms and their 21 `upscaling` blits 2.7 ms), the transparent 3D pass about 32% (7 ms; not split further), the main opaque 3D pass about 13% (2.8 ms), UI 5%. Grass High against Off was within the noise (±1 ms). |
| Woodland wilderness, Lighting High, 214,514 blades of grass | about 21–26 ms | Main opaque 3D 15–21 ms (trees and grass). Grass High against Off, alternating twice: +4.0 and +7.1 ms on the main opaque pass, about +4.5 ms of about 21 ms, so grass is about 18% of the frame there. Radiance only about 2 ms here. |

**`U16` indices (adopted):** as the terrain is well over 20% of the world map's GPU frame, `build_chunk` now uses `Indices::U16` (a `const` assert keeps a chunk's points within 65,536). Screenshots before and after at the same time and place differ only in the player's model (its idle breathing) and single pixels of drifting cloud. No measurable change in GPU time, as expected: at the higher clock 2.4 MB fewer index bytes a frame is about 0.01 ms.

**Recommendation:** the terrain is most of the world map's GPU frame, but that frame is small (about 2.4 ms at a proper clock, against 16.7 ms for 60 frames a second), and more than half of the terrain's cost is per pixel (its fragment shader: lighting, vegetation, the window cut), which slimmer vertices don't touch. The per-vertex part (about 0.8 ms) is vertex shading and triangle set-up more than reading vertices (15 MB a frame is about 0.05 ms of bandwidth), so packing vertices to 16 bytes might save 0.1–0.3 ms for a vertex shader of our own to keep in step with Bevy's. Not worth it now. In sites the costs are elsewhere: radiance's passes and the transparent pass in towns, trees and grass in the wilderness. Worth measuring again with the screen on (to keep the GPU's clock up) before acting on any of it, and on the web, where WebGL is slower per draw.

## Shadows in sites (shadows plan PRs 1 to 4, 6 and 7, 2026-12-23)

**Method:** the native dev build, a 64 × 64 temperate rainforest development area with no creatures, camera at 50° and 800 units, sunny; `client.radiance`'s `gpu_ms` summed over its passes, 12 samples a setting, each setting twice in turn. The laptop's screen was asleep, so the GPU ran at a low, drifting clock (about 400 MHz; totals moved by 40% between runs of the same setting): compare shares, not milliseconds.

| Setting | Total | Shadow map pass | Main opaque pass | Main transparent pass |
| --- | --- | --- | --- | --- |
| Shadows Off | 28.6 / 23.6 ms | 0 | 17.9 / 14.4 | 5.2 / 4.5 |
| Shadows Low | 34.2 / 26.4 ms | 1.2 / 0.9 | 21.3 / 16.5 | 5.7 / 4.3 |
| Shadows High | 31.0 / 20.4 ms | 1.4 / 1.0 | 19.4 / 12.5 | 5.0 / 3.4 |
| High, soft patches hidden | 26.7 / 30.0 ms | 1.4 / 1.6 | 18.2 / 20.6 | 1.9 / 2.1 |

The shadow map is about 4 to 5% of the frame (1 to 1.4 ms at that clock), Low and High alike, and the opaque pass keeps the same share (61 to 63%) with it on or off, so looking shadows up costs nothing that shows here. Crowns needed no simpler casters. The soft patches are about 8% of the frame, all of it the transparent pass: more than the shadows. If woodland needs to be quicker, look at them (and at grass) first.

**Buildings, walls and furniture casting (PR 3):** a town street (a made-up Town, seed 3, camera at 50°, 16:00), 2400 × 1350 pixels, the GPU at a proper clock this time (1.8 to 2.5 GHz); 12 samples a setting, two rounds.

| Setting | Total | Shadow map pass | Main opaque pass |
| --- | --- | --- | --- |
| Shadows Off | 2.29 / 1.50 ms | 0.01 | 0.38 / 0.38 |
| Shadows Low | 1.77 / 2.89 ms | 0.04 | 0.53 / 1.09 |
| Shadows High | 2.70 / 1.77 ms | 0.06 | 0.52 / 0.54 |

Totals swing by more than the shadows cost (radiance and what else the computer was doing). The shadow map itself is next to nothing in a town, as each floor's casters are one plain mesh; looking shadows up adds about 0.15 ms to the opaque pass. Casters are built on the CPU only when what stands on remembered cells changes.

**Creatures casting, and models taking shadows (PR 4):** a 32 × 32 grassland development area with 60 people, about a dozen in view, 3200 × 1894 pixels; 10 samples a setting, two rounds.

| Setting | Total | Shadow map pass | Main opaque pass | Main transparent pass (models) |
| --- | --- | --- | --- | --- |
| Shadows Off | 2.49 / 2.40 ms | 0.01 | 0.98 / 0.99 | 0.35 |
| Shadows High | 2.67 / 2.71 ms | 0.10 | 1.16 / 1.17 | 0.36 |

About 0.25 ms in all: one draw a creature in the shadow map, and next to nothing for models looking shadows up.

**Trunks and tall furniture blocking lamps (PR 6):** the same 64 × 64 rainforest and a made-up Town (seed 3), at night with the Light spell on the player, Lighting High; the program before and after in turn, twice, 10 samples each. The screen was asleep again (totals 21 to 34 ms), so compare radiance's passes (`main_opaque_pass_2d`) as a share.

| Place | Before | After |
| --- | --- | --- |
| Woodland | 1.20 of 21.2 ms (5.7%), 1.82 of 29.5 (6.2%) | 2.41 of 33.6 (7.2%), 1.63 of 24.7 (6.6%) |
| Town | 1.48 of 25.0 (5.9%), 1.32 of 22.4 (5.9%) | 1.15 of 21.4 (5.4%), 1.32 of 24.7 (5.3%) |

About 1% of the frame among trees (the distance field has more to step round, and probes in trunks look for their edge), nothing that shows in a town. The mesh of blockers is made again only when what is remembered changes.

**Creatures blocking moving lights (PR 7):** `client.radiance passers=` on and off in turn in one copy, Lighting High, three rounds of 12 samples; radiance's passes (`main_opaque_pass_2d`) as a share of the frame. A made-up 36 × 24 room with 21 people round a campfire (the GPU at a proper clock), and The Way Inn's main room (six fires; screen asleep, a low and drifting clock).

| Place | Without | With |
| --- | --- | --- |
| 21 people round a fire | 0.31 of 1.13 ms (27%) | 0.37 of 1.20 ms (31%) |
| The Way Inn | 14.6, 13.8, 8.6% | 13.7, 17.6, 15.1% |

About 0.06 ms by the fire; the inn's rounds differ by more than any cost. At first every light looked at every creature, before looking for walls, and radiance nearly doubled in the inn (about 3 to 5.5 ms at the low clock) for nothing to be seen. So each light has a bit for each creature near enough to it, and walls are asked first.
