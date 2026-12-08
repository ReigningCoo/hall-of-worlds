# client: animation

Poses creatures' skinned models (animation plan, `docs/context/animation.md`): every model walks by how far it moved, in a gait for its body plan read from its rig, and stands with idle motion. It writes joint `Transform`s only; the models, joints and their places are `view3d`'s. Abilities begun (`common::Acting`, from the server's `AbilityStarted`, for the player and everyone seen) are acted out as a layer over the arms and trunk: melee swings by weapon and hold, punches and kicks, beasts' bites and claws, Defend and Bash with a shield (PR 3); Ranged Attack by what is held: bows drawn, loosed and an arrow fetched, crossbows aimed and spanned, blowguns, throws overhand or from the side, slings, bolas and lassos whirled, nets cast (PR 4); a flinch when harmed. Casting and activities come in later PRs.

## Files

- `crates/client/src/animation/mod.rs`: `AnimationPlugin` (`action::take_acting` and `notice_flinches`, then `apply::animate`, in `Update`, after `view3d::View3dSystems::Place`); `Frozen` (resource: the debug API's hold, a phase and pace for every walk, or `off` to write no joints, and `act`, every action held so many seconds in).
- `apply.rs`: `animate`: for each `view3d::ModelAnchor` with a model (corpses, `common::Lying`, left alone), gives it a `Walker` the first frame, moves the stride on from its token view's place and the anchor's turn, then writes the pose into its joints (`view3d::ModelJoint`): rest eased into walking by `Walker::moving`, idle laid on top unless Reduce Motion, then the owner's action (`action::act`, laid `over` by its weight) and flinch, the trunk's `lift` added to its rest place.
- `pose.rs`: `Pose` (a turn per joint in the rig's order and the root's lift, millimetres): `rest`, `turn`, `turn_about`, `mixed` (slerp between two), `and` (one laid on another).
- `stride.rs`: `Walker` (component on the anchor: phase in strides, pace in leg lengths a second eased over 0.15 s (0.6 s under Reduce Motion, whose tokens jump a cell at a time), `moving` and `trot` eased over 0.25 s, an idle seed). `advance` moves the phase by horizontal distance ÷ stride length, never by time; turning on the spot counts as a small circle walked; a move over 4 m or 6 leg lengths in a frame is a jump, not a stride. `freeze` for the debug API.
- `gait/mod.rs`: `walk(body, joints, walker)`: the full walking pose. `gait/body.rs`: `Body::of(rig)`: legs and arms as `Chain`s (joints from the body out, role, side, nth, upper, `reach`: a hanging leg's height or a spreading leg's reach along the ground, `out`), necks, heads, tail, a taur's upper trunk, `bird` (two legs and no hands), `reach` (the walking legs' average).
- `gait/step.rs`: the no-slide maths: `stride_shape(pace)` (duty 0.65 down to 0.4, swing as a sine 0.25 up to 0.45), `stride_length`, `swing_for` (each leg's own swing for the body's stride, so short and long legs keep the same ground), `leg_at` (on the ground the foot goes back evenly with the body; in the air it eases forwards and lifts).
- `gait/legs.rs`: `step_legs`: each leg swung from its hip (about the axis across its way out, so spreading legs swing along the ground and lift by turning up), hanging legs bending by role as the foot lifts (`bends`), the lag between legs (`lag`: two in turn; four hind, fore, hind, fore walking or in diagonal pairs trotting by `trot`; many alternating along and across in a slight wave), the body lowered as far as the planted legs' angles take the hips down. Answers each leg's angle.
- `gait/arms.rs`: `swing_arms`: arms forwards with the other side's leg (a person's, else hind, else a many-legged body's front pair), elbows bent more on the way forwards. Wing-arms stay folded.
- `gait/head.rs`: `head_and_tail`: a bird's head held back through each step then darting forwards, kept level; a beast's nod twice a stride; tails swaying with the stride and lifted with pace.
- `idle.rs`: `idle`: breathing (arms out, neck), sway (neck, a taur's upper trunk), a slow glance, a tail's swish, each model on its own seed; weighed down while walking but for the tail.
- `action/mod.rs`: the action layer. `take.rs`: `take_acting` (sets `common::Acting` on the player, `who: None`, or the `Other` with that id; Defend held at least `GUARD_SECONDS`; a cancelled `AbilityLanded` brings `ready` to now). `timing.rs`: `moment(acting, now)`: `weight` eased in through the wind-up (at least `WIND`), `stroke` 0 to 1 over `STRIKE` once it lands, eased out until ready or `RECOVER` after the strike; called off (`ready` before `lands`) it eases out over `CALLED_OFF` unstruck. `chosen.rs`: `Move` (Slash, Thrust, Overhead, Punch, Kick, Bite, Claw, Guard, Bash) and `choose(acting, held, body, kind)`: by ability, then what is held (`common::Wield`; two weapons by `nth` in turn; points thrust, edges slash, polearms and heads overhead), else punches in turn, else the kind's natural weapon (claws or hooves with forelegs, spurs kick, the rest bite); `None` for abilities with no move yet. `limb.rs`: turns in the model's terms (`aim`, `fold`, `knee`, `trunk`, `sign`). `layer.rs`: `Action` (turns for the joints taken, a trunk turn, a lift) and `over(pose, rig, weight)` (the trunk turned with the legs and tail on a root trunk kept as walking had them). `melee.rs`: `melee(chosen, stroke, body, joints)`: each arm move's wound and struck ends, the other arm on a two-handed grip or kept up for a punch, a shield's forearm across the chest (`ACROSS`) so it faces forwards. `natural.rs`: kick (a leg's hip and knee), claw (a foreleg raked down), bite (necks and heads darting). `flinch.rs`: `Flinching` (on the owner, from `view3d::TokenFlash` changing) and `flinch_pose` (0.35 s, trunk and head back).
- `action/act.rs`: `act(acting, now, held, body, kind, joints)`: the layer and its weight, a shot's (`shot_moment`, `shot_of`, `shooting`) or a melee move's (`moment`, `choose`, `melee`); `None` with no move yet.
- Shots (PR 4): `shot.rs`: `Shot` (Bow, Crossbow, Blowgun, Overhand, Sidearm, Whirl, Net; `Shot::of(family)`) and `shot_of(held, body)` (`Aimed`: the way and the hand holding it): a ranged weapon (`common::Held::Ranged`'s family), else a held weapon thrown from its hand, else a dart from the hand without the shield; beasts none. `shot_timing.rs`: `shot_moment` (`Stage::Draw` through the server's wind-up, `Loose` over `LOOSE` as it lands, `Reload` until ready; raised over 0.25 s unless `Acting::chained`, lowered only after ready, called off lowered unloosed). `shot_keys.rs`: each way's `Keys` (ready, aimed, loosed, an optional fetch halfway through reloading, `aim_at`, `level`: the hand kept turned so a bow stays upright, a crossbow level, a blowgun ahead; `whirl`, `span`). `shooting.rs`: `shooting(aimed, moment, body, joints)`: the keys followed, whirled overhead (slings, bolas, lassos) or spanned in strokes (crossbows, whatever the tool: others' tools aren't seen), the hand (`joints[2]`) turned by `level`.
- `debug_api.rs` (feature `debug-api`): `client.stride`; `act_api.rs`: `client.act`.

## Public API

- `AnimationPlugin`. It sets `common::Acting` itself, from the server's messages.

## Depends on

- `view3d`: `ModelAnchor` (model shown, its joint entities), `ModelJoint`, `TokenView` (owner, the root's place), `MODEL_SCALE`, `View3dSystems::Place`.
- `common`: `Rig` and `rig::JointRole`, `Lying`, `Preferences` (Reduce Motion), `Acting`, `Other`, `Wield`/`Held` (`TokenModel`'s `held`).
- `view3d`: `TokenFlash` (flinches). `player::Player`. `connection::FromServer`. `shared::combat` (weapon types, `GUARD_SECONDS`), `shared::creature` (natural weapons).

## Used by

- Nothing; it writes the joints `view3d` made.

## Notes

- Distance comes from the token view's place (its owner's `SmoothPosition` × the view's cell), horizontally, so it holds on levels, the world map and in the Hall alike, for the player and everyone else.
- Reduce Motion keeps walking and actions and drops idle motion (owner, 2026-12-07).
- Spells and activities have no move yet (`act` answers `None`): PRs 5 and 6.
- A shot's weapon stays raised through reloading and is lowered only after ready; the next shot within 0.4 s of ready begins raised (`Acting::chained`, set by `take_acting`), so automatic shooting never drops it between shots.
- `client.pose` bends joints that `animate` rewrites every frame: use `client.stride {off: true}` first.
- Bone directions: a joint's rest rotation is identity in its parent's space, so a hanging limb swings forwards by a negative turn about x, its knee bends back by a positive one; left is +x.
