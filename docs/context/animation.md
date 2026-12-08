# Creature animation plan

Creature models (`item_art::CreatureModels`, drawn by `view3d`'s `sync_models`) stood in a rest pose and slid as they moved. This plan animates them: walking first, then weapon swings, spell casting (hand movements in the style of superhero and martial arts films), and later any activity.

## Owner's decisions (2026-12-07)

- Others are seen acting: the server tells every client that can see a creature when it starts an ability, not only its own and those aimed at it.
- Casting uses shoulders, elbows, wrists and the trunk now; finger bones on hands (and gloves fitting them) are a later task (`todo-finger-bones`).
- Reduce Motion keeps actions (walking, swings, casting) and drops idle motion (breathing, sway, tail swishes).
- A spell's gesture is built from its steps, one after another as the server times them: the effect a flourish, the where how it is sent.

## Approach

**GPU skinning with Bevy's own `SkinnedMesh`**, poses written procedurally in code. Rotations about joints fit any body's proportions (every model is generated, so authored clips would not fit), and only joint `Transform`s change each frame, never an asset (skinning matrices are Bevy's per-frame uniform, fine on WebGL 2 up to 256 joints).

- **Weights by position, not by triangle** (`item_art/model/weights.rs`): each vertex shares its nearest bones by a pure function of where it is, so flat-faced pieces' corners in one place always move alike and nothing cracks; near a joint both bones share it, so elbows and knees bend smoothly. The flash keeps its per-triangle `ATTRIBUTE_BODY_PART`, tested against the rest pose.
- **Held things rigid to the hand** (the hand's last bone), a slung shield and sheathed weapons rigid to the trunk, never by nearest bone, which would split a long blade or polearm.
- **One rig per model** (`common::Rig` on `ModelMeshes`, from the `Layout`: joints with their `BodyPart`, parent, rest place, role and side; a tail of 3 bones beyond what `Bones` tags), the inverse bind poses one asset per model. **Joint entities per token** under its `ModelAnchor`; every piece, hull, skin and x-ray copy shares them. A joint turns about where its bone starts.
- **Layers of pose:** a base layer (stand, walk) on every joint, and an action layer (swing, cast, activity) taking the arms and trunk while the legs keep walking; blended in and out.
- **Walking by distance, not time:** the stride's phase advances by how far the token moved, so feet don't slide at any speed; a gait per body plan from the rig's roles.

## PRs (4, 5 and 6 independent of each other once 3 has merged)

1. **Skinned models, no visible change** (built): `item_art/model/rig.rs`, `weights.rs`, joints on parts, hulls and skin, held pieces rigid (`character::dressed`, `held::held_in_hands`); `common::Rig`; `view3d`'s joint entities (`ModelJoint`) and `SkinnedMesh` on every piece and copy; `hull.wesl` and `model_flash.wesl` skinned under `SKINNED` (`token/skinned.rs` gives their pipelines the joint attributes; the model x-ray is the hull's, so `xray.wesl` is untouched). Skinned bounds stay the mesh's own, so the far-below-ground sorting trick still holds. Debug API `client.pose`.
2. **Walking** (built: `client: animation`). Poses and blending, stride by distance (feet kept on the ground by `gait/step.rs`'s sums), gaits per body plan (two legs, four in a walk or trot by speed, many in alternating waves, birds' head bob, taurs as both), idle (off under Reduce Motion), applied into the joints after `view3d`'s `Place`; `client.stride` freezes a phase.
3. **Swings, and others' abilities seen** (built: the server's `entities/acted.rs`, `connections/acted.rs`; `common::Acting`, `common::Wield`; `client: animation`'s `action/`; debug API `client.act`). Server: `AbilityStarted` to every client that can see `who`. Client: `common::Acting` per token (wind-up, strike, recovery); the action layer and melee by weapon type and hold (slashes, thrusts, overhead, two-handed, dual wielding, unarmed, beasts' bites and claws, Defend, bash); a flinch on `TokenFlash`. A shield's forearm is set across the chest outright, as folding the elbow alone tips its face up; Defend holds at least `GUARD_SECONDS`.
4. **Ranged** (built: `client: animation`'s `action/shot*.rs`, `shooting.rs`; `common::Held::Ranged` carries the family, `Acting::chained`). Bows drawn by the server's wind-up, loosed and an arrow fetched over the shoulder through the reload; crossbows raised and aimed, spanned leaning over in strokes; blowguns; throws overhand (darts, thrown blades and clubs, spear-throwers) or from the side (throwing sticks, boomerangs); slings, bolas and lassos whirled overhead; nets cast with both hands. The hand holding the weapon is turned to keep it as it hangs (a bow upright). Kept raised shot after shot.
5. **Casting** (built: `shared::spell`'s `gesture.rs`, `protocol::CastNews`, the server's `cast/told.rs`; `client: animation`'s `action/cast/`; debug API `client.gesture`). Each effect a flourish gathering the power (fire fists pulled back, water circles, air arcs, earth a stamp and push, curse and poison clawing, healing and blessing open palms, Void hands crossed then pulled apart), each where how it is sent (Touch reaching out, Missile a thrust, Beam a two-handed push held, Surround arms wide in a turn, Point a raised hand), merged wheres chaining. The server tells the caster and onlookers the spell's beats as it begins (a message of its own beside `AbilityStarted`, `ServerMessage::Cast`) and each beat as it resolves, so gestures follow its timing, missiles' flights included.
6. **Activities.** A table of activity poses and loops (felling, crafting at benches, gathering, eating and drinking, collecting water, butchering, placing furniture, sitting on seats).

Later, not here: finger bones for hand shapes; mobs' own action sets; death falling into the corpse's lying pose.

## Checking

Screenshots by `dev_tools` with `HOW_DATA` in a scratch folder and the debug API (`client.stride {phase, pace}` holds every walk at a point of its stride; `client.stride {off: true}` stops animation so `client.pose` bends a joint by name on every model in sight, `rest` puts them back; joint names as `common::RigJoint::name`: `arm.left.1` the elbow, `leg.right.1` the knee, `neck`, `upper.` before a taur's upper body, `jointedleg.left.2.1` a spider's third leg's knee).
