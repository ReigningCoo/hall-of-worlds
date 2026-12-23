# Plan: shadows in sites and the wilderness

Trees and everything else on a level sit on the ground in any light, throw shadows from the sun or the brightest moon, and block lamps in the dark, in 7 PRs. All are built.

**Owner's decisions (2026-12-21):**

- Everything standing throws sun shadows, buildings and walls too.
- A shadow's length is capped at about 2.5 × the thing's height; its direction is true.
- Lamps are blocked by trunks and tall things, and by creatures too: that is tried last, and shown to the owner before it is kept.

Purely visual: `LightGrid`, sight and every shared rule stay as they are.

## Why things floated

- Site surfaces are unlit. `sight_mask.wesl` takes all its light from radiance, which adds the sky's light evenly to every probe under open sky (`cascade.wesl`, `sky_over`), so the sun has no direction there.
- Every drawn thing is `NotShadowCaster`, and no `DirectionalLight` is on in this view (only the world map has sun shadows).
- Radiance's scene, which lamps shine through, holds only walls and closed doors (`radiance/walls.rs`), so lamp light passes through trunks.

## PRs

| PR | What | Main files |
| --- | --- | --- |
| 1 | **Soft patches** (built) under trees, plants, furniture, decor, bags, fires, creatures and bodies | `dungeon_map/ground_shade/`, `common::GroundShade` |
| 2 | **Sun shadows** (built): the shadow light, receiving in the shaders, the setting; trees and plants cast | new `dungeon_map/sun_shadows/`, `daylight/outside.rs`, `trees.rs`, `fruit.rs`, `sight_mask.wesl`, `radiance/{cascade,gather}.wesl` |
| 3 | **Buildings** (built) with roofs, walls, ramparts, fences, hedges, furniture and decor cast | `sun_shadows/standing.rs`, `mesh/casting.rs`, `walls/casting.rs`, `decor.rs` |
| 4 | **Creatures** (built) and players cast, posed as they are, bags too; models receive | `common/sun_caster.rs`, `view3d/token/model.rs`, `ground/spawn.rs`, `model_light.wesl` |
| 5 | **Bases gone** (built): no base discs, health bars by feeling, the target's ring on the ground | `view3d/token/`, `entities/health_bars/`, `target/ring_material.rs`, `view3d/ring_ground.rs` |
| 6 | **Lamp shadows** (built) from trunks, standing barrels, wardrobes and tall racks | `radiance/blockers.rs`, `dungeon_map/radiance_floors/blockers.rs`, `radiance/{things,cascade,bounce}.wesl` |
| 7 | **Creatures block moving lights and fires** (built; Lighting's Medium and High only, the owner's choice on seeing it, 2026-12-23) | `radiance/passers.rs`, `passers.wesl`, `dungeon_map/radiance_floors/passers.rs` |

PR 6 doesn't need 2 to 5. PR 7 needs 6, and waited for the owner's look. The rest go in order.

## Soft patches (PR 1)

One rule for everything: a `Patch` is a rectangle as dark as it gets, fading out over a margin by a soft round picture. A trunk's is small and dark, its crown's wide and faint, a piece of furniture's its whole outline plus one for each leg on the floor. Patches are cut along each cell's four ground triangles, so they lie flat on any slope, and are left out over water, holes and stairs down; a crown's is left out indoors.

- What stands still is marked where it is spawned with `common::GroundShade`, so only what is drawn has a patch. Trees and fungi, which are remembered, are marked only while some of them is in sight. Furniture is drawn by cell in the level's meshes, not as entities, so its patches come from its `Part`s (`furniture::floor_boxes`).
- Creatures' are laid again each frame one moves, from their tokens that are shown.
- The meshes are cut at the edge of sight as plants are. Traps never have a patch, as one would give a hidden trap away.
- They show with Graphics › Shadows off too.

## Sun shadows (PRs 2 to 4)

One Bevy `DirectionalLight` with a shadow map, used only for its shadow (next to no illuminance, so plain lit materials don't change).

- **Casters** are separate, simple, shadow-only copies on a `RenderLayers` layer of their own, which the light sees and the camera doesn't. Shadows stay whole when walls are cut down or drawn from one side only, and the sway, mask and grass vertex stages aren't needed. Only what the client has seen or remembers casts, so nothing leaks.
- **Receivers:** cascade 0 writes "under the sky" in its unused alpha, `gather.wesl` passes it on in the light picture's alpha, and `sight_mask.wesl` and `model_light.wesl` take away the brightest body's share of the sky's light where the shadow map says shaded. Lamps, bounces and indoor light stay as they are.
- **Strength** is that body's share of the sky's light, faded by cloud, so overcast days leave mostly the soft patches. None in the Hall, underground or during lightning.
- **Direction** from `OutsideLight` (which gains the body's height and share), capped for low sun, eased over about a second when the game hour changes; at once with Reduce Motion.
- **As built (PR 2):** `dungeon_map/sun_shadows/`. Bevy gives a view the lights that share a render layer with it, and a light's shadow map the things that share one with the light. So the light is on `view3d::SHADOW_VIEW_LAYER` (2, which the camera is on too, with nothing on it) and the casters' own layer (3), never on the scene's: nothing casts but the copies made by `CasterMaterial::casting`. PRs 3 and 4 only spawn more of those. The shader side is `sun_shade.wesl`'s `shaded`, which `sight_mask.wesl` and `model_light.wesl` import.
- A shadow takes 0.6 (`SHADE`) of the body's light, the rest coming from the sky all round, worked out from the light as shown (at least Brightness's least light, which is well over most moons' at night, so moonlight's shadows would otherwise vanish). Faces turned from the light are wholly in it, eased over the last few degrees (`GRAZING`).
- **What stands (PR 3):** one shadow-only mesh for the player's own floor and one for each storey over it (`sun_shadows/standing.rs`), built from the level by `mesh::Casting`, never from the drawn meshes, which are cut down near the player and lack the sides nobody sees. Walls and openings have casters of their own (`walls/casting.rs`: full-height bars, with the holes of windows and open doors); ramparts, fences, pens, hedges, furniture and towns' buildings with their roofs are built by the same code as is drawn, into meshes only the shadow light sees (`Scene::casting` makes a town's buildings whole whatever the camera). Faces flat on the ground are left out.
- Only remembered cells cast, and only those out in the open or beside it: indoors nothing takes the sun, so a wall further in would cost for nothing. A town's building casts whole once any of it was seen, as it is drawn. None in caves, whose open cells are holes in their roofs, and none for a storey the client doesn't have.
- They are built again when the level, the storeys above or the ground change, or when what is remembered grows by a cell something stands on; never for the camera.
- A wall's top takes its shade as if at full height (`sight_mask.wesl`), as a wall cut down near the player lies inside its own caster.
- **Creatures (PR 4):** one copy of a model's hull (all of it as one mesh) with the model's own joints, a child of its anchor, so its shadow walks, lies, flies and shrinks away with it, and a creature out of sight, whose view is hidden, throws none. Bags, casks and logs cast in sight or remembered.
- As the player casts everywhere, the light is on by whether any of the level has the sky over it (`light.rs`'s `has_sky`), no longer by whether anything casts.
- **Models take shadows (PR 4):** `model_light.wesl` takes the sun's part away as `sight_mask.wesl` does. A model is drawn from the very mesh that casts, so the shadow is looked up 3 units (`OWN_SHADOW`, an eighth of a cell) towards the light: nothing speckles, and a limb throws none on its own trunk; a side turned from the light is still in shade. Trees and plants don't take shadows yet: their materials don't use `model_light.wesl`.
- **The world map (found in PR 5):** nothing there throws a real shadow in play. Its lights keep Bevy's usual shadow distance (150 units) while its camera is 1,100 away, 330 at the closest. With the distance fitted to the view (as `sun_shadows/reach.rs` does) and the lights on `CASTER_LAYER` too, figures would cast cleanly, with no speckling (tried close up), but so would every mountain: a change of look for the owner to decide, so left as it is.
- **Setting:** the existing Graphics › Shadows (Off, Low, High) covers sites too, with the same 1024 / 2048 map. Off keeps the soft patches.

## Lamp shadows (PRs 6 and 7)

Blockers drawn black into radiance's raw scene beside the walls, so both direct lights (`clear_line`) and fixed lights stop at them. At least one probe wide (a quarter cell), as trunks are thinner than the light's grid. Anything holding or carrying a light never blocks its own.

- **What blocks (PR 6):** `dungeon_map`'s `LampBlockers`: trunks (wild and fruit, not stumps or trees growing back), standing barrels, wardrobes, wine racks and cask racks at least 0.9 of a cell high, on remembered cells. The light is 2D, so a shadow runs to the edge of the light: tables, chests, crates and the like are left out. Anything on a cell with a fixed light (candles on a barrel) is left out too.
- **Nothing goes dark itself (PR 6):** a thing isn't a wall: its top is seen, and probes stand inside it. Its pixels have an alpha of their own (`things.wesl`), also saying whether it is under the sky, and a probe inside one starts its rays at its edge. So tops, trunks and the ground at their feet are lit as before, and daylight is untouched.
- **Creatures (PR 7) are never drawn into the scene:** drawn in, a walker's edges would step an eighth of a cell at a time (worked out beforehand: its shadow stood still in 36 of 59 frames, then jumped). Each creature shown is a soft circle handed to cascade 0 (`LampPassers`, at most 32, the nearest), which works out what share of each moving light's width gets past it. Every part of that is continuous, so a shadow glides. Each light looks only at the creatures within 1.5 × its reach, their shadows fading from the reach out.
- **Which levels:** Graphics › Lighting's Medium and High; Low has none (owner, 2026-12-23).
- **Which lights:** those lit directly: carried lanterns, a light spell on someone, campfires, hearths and missiles. **Not** sconces, candles, chandeliers, glowing fungi or daylight, which are discs the cascades soften: nobody throws a shadow from those. Darkvision's grey isn't a lamp, so nothing blocks it.
- **Nobody blocks their own light, or goes dark themselves:** a circle fades out as the light, or the place lit, comes inside it.
- **Who:** creatures the player is shown (a hidden one's shadow would give it away), by height: none up to 0.35 of a cell, all from 0.7. Never bodies, swimmers or anything flying. Shadows fade over a quarter of a second as someone comes into sight or goes.

## What the plan left

- Nobody throws a shadow from sconces, candles, chandeliers or daylight, so The Way Inn looks as it did.
- Beyond 32 creatures in view near lights, the furthest have none, and one may pop in or out.
- Not tried: a browser or phone, and a second real player's lantern.
- Unexplained from PR 6's checks, seen in single frames of screenshots taken while walking: trunks' lamp shadows missing, and grass drawn only in some.

## Risks to settle early

- **Web (settled in PR 2 from Bevy 0.20's source; not tried in a browser):** WebGL 2 allows one directional light and one cascade a view. Bevy sorts out the lights not sharing a layer with a view before it counts them, so `item_art`'s picture lights (layers 16 up) never take the site view's place, and one cascade is used everywhere. The shader still looks for a light with shadows on and otherwise draws none, leaving the soft patches.
- **Cost:** a remembered wood can hold thousands of trees. Casters share meshes and one material, and the shadow distance is held to the view. If High adds more than about 2 ms in woodland, use simpler crown meshes.
- **Speckling or gaps at feet:** tune the light's bias. Trees don't shade themselves.

## Checking

- Unit tests: capped direction, strength by cloud and body, which things cast or block, a light's holder never blocking it, patches following the ground.
- A development copy's `client.screenshot` before and after: woodland at noon, dawn, overcast, full moon and dark with a lantern; a town street at noon and dusk; a castle room by a window (must not change); a cave; the Hall; turning the camera beside a cut-down wall (its shadow must stay put).
- GPU time from `client.radiance`'s `gpu_ms` in woodland and a town with Shadows Off, Low and High, recorded in `optimisations.md`, with the screen on.
