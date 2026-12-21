# client: starfield

A faint, sparse starfield where the Hall of Worlds and The Way Inn would show the black void (owner, 2026-12-19): stars at infinity, so turning or tilting the camera turns them, but walking or panning never moves them. Drawing only; nothing in it is a rule. Not on sites, the wilderness or the world map.

## Files

- `src/starfield/mod.rs`: `StarfieldPlugin`; registers the material, spawns the sphere at startup, keeps it on the camera in `GameView::Dungeon` after `View3dSystems::Place`, and shows or hides it every frame.
- `src/starfield/material.rs`: `StarfieldMaterial` (unlit, opaque, no prepass or shadows, no culling as it is seen from inside, no depth write; one `vec4`: `x` density, `y` the brightest stars' brightness).
- `src/starfield/place.rs`: `Sky` (the sphere, `NoFrustumCulling`), `spawn_sky`, `follow_camera` (translation only, never the camera's turn), `show_sky` (visible only in `GameView::Dungeon` on a level `shows_stars`), `shows_stars` (`LevelKind::Hall` and `LevelKind::Inn`, both floors).
- `assets/shaders/starfield.wesl`: the vertex shader puts the sphere at the far plane (clip `z` 0: Bevy's depth runs from 1 near to 0 at infinity), so everything drawn covers it; the fragment shader takes the direction from the camera, finds its cube face and cuts it into grids in three layers (160, 60 and 22 squares across, 12% holding a star each, dim to bright), each star at a hashed spot away from its square's edges with a hashed brightness and a slight blue or yellow tint for some, its size in pixels by `fwidth`, so it stays a crisp dot of a few pixels at any zoom. No twinkle: nothing moves, so Reduce Motion has nothing to do.

## Public API

- `StarfieldPlugin`. Nothing else.

## Depends on

- `common`: `CurrentDungeon`, `GameView`.
- `view3d`: `ViewCamera`, `View3dSystems::Place`.
- `shared`: `protocol::LevelKind`.

## Notes

- The sphere's radius (10) doesn't matter, as the shader places it at the far plane; it only has to sit between the camera's near and far planes.
- It is on the default render layer, which only the view camera draws (the sight mask, radiance, item pictures and the planet view have their own).
- Unlit and drawn by its own material, so neither radiance nor fog lights or dims it.
- The uniform is a whole `vec4` (WebGL 2's 16 bytes).
