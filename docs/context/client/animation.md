# client: animation

Poses creatures' skinned models (animation plan, `docs/context/animation.md`): every model walks by how far it moved, in a gait for its body plan read from its rig, and stands with idle motion. It writes joint `Transform`s only; the models, joints and their places are `view3d`'s. Actions (swings, casting, activities) come in later PRs as a layer over the arms and trunk.

## Files

- `crates/client/src/animation/mod.rs`: `AnimationPlugin` (`apply::animate` in `Update`, after `view3d::View3dSystems::Place`); `Frozen` (resource: the debug API's hold, a phase and pace for every walk, or `off` to write no joints).
- `apply.rs`: `animate`: for each `view3d::ModelAnchor` with a model (corpses, `common::Lying`, left alone), gives it a `Walker` the first frame, moves the stride on from its token view's place and the anchor's turn, then writes the pose into its joints (`view3d::ModelJoint`): rest eased into walking by `Walker::moving`, idle laid on top unless Reduce Motion, the trunk's `lift` added to its rest place. The order of layers is where PR 3's action layer goes.
- `pose.rs`: `Pose` (a turn per joint in the rig's order and the root's lift, millimetres): `rest`, `turn`, `turn_about`, `mixed` (slerp between two), `and` (one laid on another).
- `stride.rs`: `Walker` (component on the anchor: phase in strides, pace in leg lengths a second eased over 0.15 s (0.6 s under Reduce Motion, whose tokens jump a cell at a time), `moving` and `trot` eased over 0.25 s, an idle seed). `advance` moves the phase by horizontal distance ÷ stride length, never by time; turning on the spot counts as a small circle walked; a move over 4 m or 6 leg lengths in a frame is a jump, not a stride. `freeze` for the debug API.
- `gait/mod.rs`: `walk(body, joints, walker)`: the full walking pose. `gait/body.rs`: `Body::of(rig)`: legs and arms as `Chain`s (joints from the body out, role, side, nth, upper, `reach`: a hanging leg's height or a spreading leg's reach along the ground, `out`), necks, heads, tail, a taur's upper trunk, `bird` (two legs and no hands), `reach` (the walking legs' average).
- `gait/step.rs`: the no-slide maths: `stride_shape(pace)` (duty 0.65 down to 0.4, swing as a sine 0.25 up to 0.45), `stride_length`, `swing_for` (each leg's own swing for the body's stride, so short and long legs keep the same ground), `leg_at` (on the ground the foot goes back evenly with the body; in the air it eases forwards and lifts).
- `gait/legs.rs`: `step_legs`: each leg swung from its hip (about the axis across its way out, so spreading legs swing along the ground and lift by turning up), hanging legs bending by role as the foot lifts (`bends`), the lag between legs (`lag`: two in turn; four hind, fore, hind, fore walking or in diagonal pairs trotting by `trot`; many alternating along and across in a slight wave), the body lowered as far as the planted legs' angles take the hips down. Answers each leg's angle.
- `gait/arms.rs`: `swing_arms`: arms forwards with the other side's leg (a person's, else hind, else a many-legged body's front pair), elbows bent more on the way forwards. Wing-arms stay folded.
- `gait/head.rs`: `head_and_tail`: a bird's head held back through each step then darting forwards, kept level; a beast's nod twice a stride; tails swaying with the stride and lifted with pace.
- `idle.rs`: `idle`: breathing (arms out, neck), sway (neck, a taur's upper trunk), a slow glance, a tail's swish, each model on its own seed; weighed down while walking but for the tail.
- `debug_api.rs` (feature `debug-api`): `client.stride`.

## Public API

- `AnimationPlugin`. Nothing else yet; PR 3 adds the action layer.

## Depends on

- `view3d`: `ModelAnchor` (model shown, its joint entities), `ModelJoint`, `TokenView` (owner, the root's place), `MODEL_SCALE`, `View3dSystems::Place`.
- `common`: `Rig` and `rig::JointRole`, `Lying`, `Preferences` (Reduce Motion).

## Used by

- Nothing; it writes the joints `view3d` made.

## Notes

- Distance comes from the token view's place (its owner's `SmoothPosition` × the view's cell), horizontally, so it holds on levels, the world map and in the Hall alike, for the player and everyone else.
- Reduce Motion keeps walking and drops idle motion (owner, 2026-12-07).
- `client.pose` bends joints that `animate` rewrites every frame: use `client.stride {off: true}` first.
- Bone directions: a joint's rest rotation is identity in its parent's space, so a hanging limb swings forwards by a negative turn about x, its knee bends back by a positive one; left is +x.
