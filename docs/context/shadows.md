# Plan: shadows in sites and the wilderness

Trees and everything else on a level sit on the ground in any light, throw shadows from the sun or the brightest moon, and block lamps in the dark, in 6 PRs. PR 1 is built.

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
| 2 | **Sun shadows**: the shadow light, receiving in the shaders, the setting; trees and plants cast | new `dungeon_map/sun_shadows/`, `daylight/outside.rs`, `trees.rs`, `fruit.rs`, `sight_mask.wesl`, `radiance/{cascade,gather}.wesl` |
| 3 | Buildings with roofs, walls, ramparts, fences, furniture and decor cast (boxes from `Level::wall_bars` and `furniture::Part`s) | `sun_shadows/`, `radiance/walls.rs`'s bar code shared |
| 4 | Creatures and players cast (same skinned mesh and joints); models receive | `view3d/token/model.rs`, `model_light.wesl` |
| 5 | **Lamp shadows** from trunks, standing barrels, wardrobes and tall racks | new `radiance/blockers.rs`, `radiance/scene.rs` |
| 6 | Creatures block lamps: softened edges, screenshots and a short run for the owner before merging; dropped if it shimmers | `radiance/blockers.rs`, `direct.wesl` |

PR 5 doesn't need 2 to 4. PR 6 needs 5, and waits for the owner's look even in away mode. The rest go in order.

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
- **Setting:** the existing Graphics › Shadows (Off, Low, High) covers sites too, with the same 1024 / 2048 map. Off keeps the soft patches.

## Lamp shadows (PRs 5 and 6)

Blockers drawn black into radiance's raw scene beside the walls, so both direct lights (`clear_line`) and fixed lights stop at them. At least one probe wide (a quarter cell), as trunks are thinner than the light's grid. Anything holding or carrying a light never blocks its own.

## Risks to settle early

- **Web:** WebGL 2 allows one directional light and one cascade, and `item_art`'s picture lights could take that place. The shader must look for a light with shadows on and otherwise draw none, leaving the soft patches. PR 2 checks this first.
- **Cost:** a remembered wood can hold thousands of trees. Casters share meshes and one material, and the shadow distance is held to the view. If High adds more than about 2 ms in woodland, use simpler crown meshes.
- **Speckling or gaps at feet:** tune the light's bias. Trees don't shade themselves.

## Checking

- Unit tests: capped direction, strength by cloud and body, which things cast or block, a light's holder never blocking it, patches following the ground.
- A development copy's `client.screenshot` before and after: woodland at noon, dawn, overcast, full moon and dark with a lantern; a town street at noon and dusk; a castle room by a window (must not change); a cave; the Hall; turning the camera beside a cut-down wall (its shadow must stay put).
- GPU time from `client.radiance`'s `gpu_ms` in woodland and a town with Shadows Off, Low and High, recorded in `optimisations.md`, with the screen on.
