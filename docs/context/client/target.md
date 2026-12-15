# client: target

Targeting creatures: the menu of choices opening on one (`fab_menu`: a right click, a right press held, or a finger held on it), Tab and Shift+Tab through them from nearest to furthest, and targets chosen for the player. The menu opening on nothing clears the target. The target gets a black reticule turning slowly on top of its token. Attacks go at the target (`abilities`); mobs' own targets are the server's and are never shown.

## Files

- `crates/client/src/target/mod.rs`: `TargetPlugin`; system order (picking, keys and automatic picks after `View3dSystems::Click`, not while connecting; `place_reticule` in `PostUpdate` before transforms propagate).
- `crates/client/src/target/choose.rs`: the rules, apart from Bevy: `Pointing` and `pointing` (a creature under the pointer is targeted, nothing clears the target, anything else answering the pointer keeps it), `Seen`, `in_order` (Tab's list: enemies nearest first, ties by id; everyone if no enemies are in sight), `cycle` (next out or in, round again; from the nearest or furthest if the target isn't among them), `nearest_enemy`.
- `crates/client/src/target/seen.rs`: `seen_now` (everyone the server says is in sight, from `common::Other`).
- `crates/client/src/target/pick.rs`: `UnderPointer` (what is under the pointer: `HoveredToken`, `HoveredBag`, `HoveredOnMap`, `HoveredInSky`), `pick_on_open` (`common::FabOpened`: on a creature's token targets it, on nothing clears the target, on anything else keeps it).
- `crates/client/src/target/keys.rs`: `cycle_by_keys` (`Action::NextTarget`, Tab; `Action::PreviousTarget`, Shift+Tab).
- `crates/client/src/target/auto.rs`: `pick_attacker` (no target in sight: whoever begins an attack on the player, `AbilityStarted` aimed at them), `pick_after_death` (the target dies in sight, `EntityGone { died: true }`: the nearest other enemy in sight, or none).
- `crates/client/src/target/attacked.rs`: `Feelings` (each creature's feeling as last seen), `notice_attacks` and `hostile`: `common::Attacked` for a blow landing on the player (a spell's harm only from someone unfriendly, as a friend's spell may catch them), the player's blow landing on someone unfriendly, someone unfriendly beginning an attack at the player, or someone seen again turned unfriendly (not when first seen: unfriendly by nature need not be after them).
- `crates/client/src/target/reticule.rs`: `Reticule`, `spawn_reticule` (black ring with four ticks pointing in, over a slightly larger white copy as its outline, so it shows on any token, both unlit; owner, 2026-11-07), `place_reticule` (on the target's `TokenView`, a little above its top, under its picture, tilted with its base (`TokenView::tilt`); hidden while the target isn't in sight; one turn in `TURN_SECONDS`, 8, still with Reduce Motion), `reticule_mesh`.

## Public API

- `TargetPlugin`. The target itself is `common::Target`; hostile actions it notices are `common::Attacked`.

## Depends on

- `common` (`Target`, `Other`, `MapPosition`, `FabOpened`, `HoveredBag`, `HoveredOnMap`, `HoveredInSky`, `Preferences` for controls and Reduce Motion, `Action`, `GameView`), `connection` (`FromServer`), `player` (`Player`), `view3d` (`HoveredToken`, `View3dSystems`, `TokenView` and its `tilt()`, `TOKEN_DIAMETER`, `TOKEN_HALF_THICKNESS`), `shared::protocol`, `shared::sheet` (`Feeling`).

## Used by

- `dev_tools` (`client.state` reads `common::Target`). `music` (`common::Attacked`).

## Notes

- Owner's rules: an enemy is a creature whose feeling is `Unfriendly`, as the server tells it: that includes a mob going after or attacking the player, whatever it otherwise feels (`Mob::feeling_shown`). Tab and Shift+Tab go through enemies only, unless none are in sight; the menu of choices can target anyone. A target going out of sight stays the target, its reticule hidden until it is seen again (after changing level too); a death out of sight is never told, so the id simply stays. Automatic picks treat a target out of sight as no target.
- Corpses (`butcher`) are never targets: they aren't `common::Other`, so the menu opening on one keeps the target, and Tab never lists them.
- Being attacked with no target in sight makes the attacker the target (owner), so an automatic Attack answers them.
- Right clicks and long presses are `fab_menu`'s (FAB menu plan, 2026-12-15): it opens the menu of choices and says `FabOpened`, which targets here at once (owner), so Attack and spells go at that creature with no item for targeting; it also writes `common::PointedAtMap`, turning the player there. A drag still turns the camera.
