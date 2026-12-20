# Fog and steam plan

The owner's decisions and the PR list (2026-12-19). All 8 PRs are built. PR 1 (this plan), PR 2 (the shared rules: `shared::fog`, `dungeon/fog.rs`), PR 3 (weather fog, lying snow and the cloud base: `shared::weather`'s `fog.rs`, the server's `sites/weather.rs`, `ServerMessage::Weather`), PR 4 (the Fog spell: `shared::spell`'s `cloud.rs`), PR 5 (fog drawn on sites: `client: dungeon_map`'s `fog/`, `fog.wesl`) and PR 6 (fog in the radiance scene: `client: radiance`'s `fog.rs`, `radiance/fog.wesl`) and PR 7 (the world map's clouds by elevation: `client: world_map`'s `sky/base.rs`, `sky/sheet.rs`, `clouds.wesl`, `terrain.wesl`) and PR 8 (the players' page `docs/weather.md`) are built. It was queued after the radiance cascades plan, which is now finished (PR 7, #1043), so the fog drawn on sites (PRs 5 and 6) builds on radiance as the only light in sites.

## Context

Fog does two jobs:

1. **Weather:** low cloud lying on high ground and mist in damp places. The cloud's height follows the weather and the land's elevation, so peaks rise through cloud and high passes sit in it.
2. **Spells:** cover that cuts sight and sound, for sneaking.

What exists today:

- **Steam** (Fire + Water, magic plan PR 11) leaves `Level::clouds` (`shared/src/dungeon/clouds.rs`): cells that sight lines go into but not through. The server keeps them 5 s a count (`server: sites/spell_marks.rs`, told as `SpellNews::Clouds`), and `dungeon_map/spell_fx/clouds.rs` draws them as puffs.
- **The world map** draws one flat cloud sheet at `CLOUD_HEIGHT` (`world_map/sky/`, `clouds.wesl`). Clouds are never shown on sites.
- **Hearing:** `shared::noise`'s `muffled` (`noise/muffle.rs`) dampens sound through walls and doors, nothing else.
- **Light on sites** is radiance cascades only (`client: radiance`): a scene picture of occluders and lights over the sight mask's area, probes pinned at 4 a cell (on Medium), the scene marking sky, lava and windows as kinds of pixel, Graphics › Lighting's Low, Medium (the default off phones) and High, and an 8-bit Low. `LightGrid` and `Sight` stay the rules.

## Owner's decisions (2026-12-19)

- **Weather fog is a game rule** as well as a look: it shortens sight and hearing outdoors, for players and mobs alike.
- **Sight thins gradually by density,** and steam becomes the thickest fog.
- **Spell fog is a new mixture, Water + Air = Fog.** Steam stays the short, harmful one.
- **A cloud base in metres:** each place gets a cloud base from the weather. Land above it sits in fog, and the world map's sheet follows the cloud base.
- **No precipitation in or above the cloud:** rain, sleet, snow and hail fall only where the ground is below the cloud base. Inside or above it none is drawn (world map or sites), there is no lightning, and Collect Water gives no Rain Water.
- **Lying snow quietens footsteps only,** to about ½ (a first guess), while snow falls and it is cold enough to lie. Other sounds are not changed by snow.
- **Drawing:** fog drawn on sites and lit by radiance, fog in the radiance scene, and the world map's cloud sheet at the cloud base with peaks showing through.
- **Docs:** the players' wiki pages.

## The rules (shared, whole numbers)

- **Fog density** is a `u8` (0 to 255) per cell of a level, the larger of:
  - the level's **outdoor fog**, only on cells where `Cell::is_outside()`;
  - **spell fog** on that cell: steam 255, Fog somewhat below 255, raised by its count.
- **Sight:** a line adds up the density of every cell it crosses, the two end cells not counted (as steam today), and stops at 255. Steam still blocks after one cell; thin mist (about 40) lets you see about 6 cells.
  - It goes in `clear_line` (`dungeon/line.rs`), so `line_is_clear`, `spots_are_clear`, `Sight::add_view*` and mobs all follow it.
  - **Light ignores fog** in the rules. As light uses the same `add_view`, `Sight` learns which it is working out (for example a `Through::Light` or `Through::Sight` argument).
- **Hearing:** `noise::muffled` also takes off a share for the fog crossed, along the same lines as walls (a full 255 about one wall). The sneak eye and mobs get it for free.
- **Weather fog:** `shared::weather` gains a cloud base per place.
  - **Cloud base** in metres above the sea, lower in damp, cold, cloudy air (from `cover`, `rain`, and `climate`'s moisture and temperature).
  - **Hill fog:** the ground's height in metres (`shared::surface`) above the cloud base, scaled by cover.
  - **Radiation fog:** where it is moist and clear, from late night to just after dawn.
  - Both are first guesses, worked out as a density from 0 to 255.
  - **Precipitation:** one rule, `WeatherField::precipitates(x, y, hours, climate, ground_metres)`, used by the client's drawing, the server's lightning and Collect Water (`shared::potion`).
  - **Lying snow:** `WeatherField::snow_lies(...)`: snow falling (below the cloud base, at or under the sleet line) and cold enough to lie (a colder threshold, a first guess). Footsteps on outside cells (`noise::Footsteps`) then sound at about ½ (`SNOW_STEP_PER_MILLE`); blows, spells, doors, calls and shots don't change. Not saved: worked out from the weather now, not a cover that lasts after the snow stops (that could come later).
  - **The server is the authority:** weather uses floats, so the server works out each level's outdoor fog (and lying snow) once a game minute from the level's world place (a wilderness level per block) and sends it. The client never works it out for the rules.

## PR split (8)

Every PR after this one needs PR 2. PRs 3 and 4 can go in either order. Radiance is finished, so PRs 5 and 6 need nothing more from it.

1. **The plan:** this file, CLAUDE.md's row, the decisions entry.
2. **Shared fog rules,** a new `shared::fog` (built):
   - **Data:** `FogDensity`, the sight cost along a line, the muffle share.
   - **On the level:** `Level::fog_at`, `set_spell_fog`, `outdoor_fog` / `set_outdoor_fog`, replacing `clouds.rs`; steam set at 255.
   - **Rules:** `clear_line` adds density up to the limit, `Sight` tells light from sight, `noise::muffled` counts fog.
   - **Steam:** `SpellNews::Clouds` gains a density; the server's `spell_marks` sets steam through the new calls.
   - **Tests:** golden tests (steam blocks as before), mist thinning sight, light ignoring fog, muffling.
   - **Context:** `shared/dungeon.md`, `shared/noise.md`, a new `shared/fog.md`.
3. **Weather fog** (built):
   - **Shared:** `WeatherField::cloud_base(x, y, hours, climate) -> metres` and `fog(..., ground_metres) -> u8`, `precipitates`, `snow_lies`; golden, range and variety tests.
   - **Server:** each level's outdoor fog and lying snow, worked out on entering and once a game minute, sent as a new `ServerMessage` (or a field of the level message); mobs' sight and hearing use them through PR 2's rules.
   - **Client:** kept in `CurrentDungeon`, used by the sneak eye.
   - **Snow:** `noise::Footsteps` takes the flag for steps on outside cells, in the server's `run_mobs` and the sneak eye. Tests: steps quieter in snow, blows not.
   - **As built:** `WeatherField::outdoors` gives an `Outdoors` (cloud base, fog, `precipitates`, `snow_lies`), hill fog where the ground is near or above the cloud base and mist from late night to just after the main sun rises (`Celestial::misty_hour`); the server sends `ServerMessage::Weather(LevelWeather)` to each player when it changes and sets it on their population's level; the debug menu's Fog Here (`ClientMessage::DevFog`) forces thick fog on a level. All numbers first guesses.
   - **Precipitation:** `precipitates` used by Collect Water's Rain Water (`shared::potion`), the server's lightning (`server_world/lightning.rs`), and the rain drawn on the world map and on sites' outside cells (`dungeon_map/rain.rs`, `precipitation.wesl`, `site_precipitation.wesl`, through the weather texture). Test: no Rain Water above the cloud base.
4. **The Fog spell** (built):
   - **Shared:** `Mixture::Fog` (Water + Air) in `spell/combination.rs`, harmless; density and time grow with the count (first guess 20 s a count, against steam's 5 s).
   - **Server:** `connections/cast/place.rs` and `spell_marks` keep it per cell with an end time, the larger density winning where it meets steam.
   - **Practice:** the Water and Air skills.
   - **Docs:** the spell tip (`spell-tip.ftl`), the players' Magic page (`docs/magic.md`), `magic-system.md`'s notes.
   - **As built:** `spell::Cloud` (Steam, Fog) on `Acts::clouds`, Fog 128 thick a pair plus 32 each more up to 224, 20 s a pair; `spell_marks` keeps each cloud on a cell with its own end, the thickest still there counting, set on the players' levels and on their mobs' copy (`Populations::set_spell_fog`: before, spell fog never reached mobs' sight); a cloud laid counts as the spell doing something, so harmless Fog practises Water and Air; the client's puffs tinted a cooler white below steam's density. First guesses listed in `magic-system.md`.
5. **Fog drawn on sites** (built):
   - **Density texture** over the level with the sight mask's mapping (`sight_lines` area, `world_shift`): spell fog per cell and outdoor fog on outside cells, eased in and out over time.
   - **Fog layer:** a shader (a low sheet or a few stacked slices) with drifting noise, cut by the sight mask, distance fading what lies behind.
   - **Lit by radiance's light texture** (and cascade 0 by direction, as walls and models take it), so lanterns glow in it; at every Lighting level, the 8-bit Low included.
   - **Steam:** the puffs (`spell_fx/clouds.rs`) give way to the layer, tinted for steam.
   - **WebGL 2:** fragment passes only; the `xtask` WebGL 2 check passes. **Reduce Motion** stops the drift.
   - **As built:** `dungeon_map`'s `fog/`: a field over the cells under the sight mask's area within the level (a texel a cell: thickness, steam and spell shares, eased in at 1.5 and out at 0.5 a second), three slices over the cells with fog and those round them, draped on the ground (`fog.wesl`): each fragment as hidden as the fog a line from the player to it crosses (12 steps; at least 0.35 of the fog where it stands), so mist thins sight as the rules do and steam hides at once, times drifting wisps, cut by the mask, tinted (mist, the Fog spell's cooler white, steam's grey) and lit by radiance's light where it is with the ambient, as models take it (cascade 0 by direction left out: fog has no facing). Spells' clouds come from `SpellNews::Clouds` into the drawing's own `SpellFog`: the client's `Level` still holds none. Never over a wall's cell (walls are drawn thin, so fog read from the next cell showed in buildings), sorted nearer than its middle so puddles and marks draw under it, the wisps fraying its edge and the mask softened so the slices' ends don't step. Checked natively in a rock cave (the Fog spell, steam) and a town at night (Fog Here, lit windows glowing through it). Trap bursts keep their puffs. All numbers first guesses.
6. **Fog in the radiance scene** (built): density goes into the scene's occlusion as partial transparency (β below 1) and adds light scattered in, so light dims through fog and haloes round lights. On the scene picture's existing kinds of pixel (sky, lava, windows), at every level.
   - **As built:** the scene picture's alpha already means floor, sky and blocking, so fog stays its own picture: PR 5's field (`dungeon_map::FogPicture`, a texel a cell, after `FogFielded`) is handed to every cascade (`radiance`'s `fog.rs`). Each ray crosses it up to where its march stopped in steps of at most half a cell (`radiance/fog.wesl`): what it found and β are scaled by what gets through, and `scatter` (0.7) of last frame's light where the fog is is added, so light builds its halo a frame at a time, as bounces do; moving lights' direct light is dimmed along its line. Light through a cell of steam is `e^-2.5` (Fog Here's 80 dims it to about a tenth in three cells, near what the rules let one see). The sky's own light on open ground is left alone, so fog by day stays bright. Off on Low (Medium and High only), costing about 0.35 ms on Medium natively in a foggy village at night; nothing at all with no fog. `client.radiance`'s `fog` and `scatter` tune it. Numbers are first guesses.
7. **Clouds by elevation on the world map** (built):
   - **Weather texture:** the cloud base in its spare alpha channel (`world_map/sky/update.rs`).
   - **The sheet** becomes a grid lifted to the cloud base in its vertex shader (`clouds.wesl`), keeping its chunky hard edge.
   - **Terrain** above the cloud base fogged in `terrain.wesl`, so peaks show through the sheet.
   - The planet view and the Hall are left alone. Graphics' Clouds setting turns all of it off.
   - **As built:** the alpha holds the cloud base in 20 m steps (`sky/base.rs`), drawn as the sea's level plus alpha × 51 units; the sheet a grid round the player at most 4 units apart (`sky/sheet.rs`); land fogged from 1 unit below the base to full 2 above by the cover, thinning out at the cloud's top (10 units × cover), so the highest peaks rise clear; no cloud shading above the base; rain falls from the base and bolts reach it. Checked natively on a Continents range at noon, peaks above the sheet. All numbers first guesses.
8. **Players' pages** (built): `docs/weather.md` (Weather and fog, under Gameplay): the cloud base, hill fog and nothing falling in or above the cloud, morning mist, fog's sight, hearing and light, the Fog and Steam spells' clouds, lying snow quietening steps, and sneaking in fog and snow (Sneak itself had no page, so its basics are there); linked from the Magic page's Fog, Alchemy's Rain Water and the Gameplay overview.

## Critical files

- **Shared:** `dungeon/clouds.rs` (replaced), `dungeon/line.rs`, `dungeon/sight.rs`, `noise/muffle.rs`, `noise/footsteps.rs`, `weather.rs`, `spell/combination.rs`, `protocol/spell_news.rs`.
- **Server:** `sites/spell_marks.rs`, `connections/cast/place.rs`, `server_world/lightning.rs`, the level visit code that sends level state.
- **Client:** `dungeon_map/spell_fx/clouds.rs`, `dungeon_map/sight_lines/` (the mask area and material), `dungeon_map/rain.rs`, `assets/shaders/sight_mask.wesl`, `radiance/` (the scene pass), `sneak_eye`, `world_map/sky/`, `assets/shaders/clouds.wesl` and `terrain.wesl`.

## Verification

For each PR:

- `cargo xtask test`: shared golden tests, the WebGL 2 check over new shaders, the file size check.
- A dev copy (`HOW_DEBUG_TITLE=Dev:`, a scratch `HOW_DATA`, the debug API) to check in play: mist seeing a few cells; steam still blocking; a Fog spell hiding a sneaking player from a mob (the sneak eye showing less); screenshots of fog in a cave and a town at night lit by lanterns; on the world map, a range with peaks above the sheet.
- A debug menu entry, Fog Here (`docs/debug-menu.md`), forcing the outdoor fog while testing.
- From PR 5 on, a browser check, as the radiance plan did.
- `cargo xtask latest` for the owner.

## Open questions

- The cloud base, hill fog and radiation fog formulas and the lying-snow threshold are first guesses, to tune in play.
- Fog's density and time per count, and how much a full 255 of fog muffles (about one wall), are first guesses too.
- Is a low sheet enough on sites, or are a few stacked slices needed to read as fog from the tilted camera?
- Should lying snow become a cover that lasts after the snow stops (saved per place)? Not for now.
