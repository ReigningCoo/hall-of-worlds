//! Every model's pose each frame, written into its joints (`view3d::ModelJoint`)
//! after `view3d` has placed and turned the tokens (`View3dSystems::Place`).
//!
//! Layers, in order: the base (walking, its legs never eased so planted feet keep
//! to the ground, settling when stopped), sneaking's crouch (the player's
//! `common::Sneaking`, others' `common::Sneaks`), idle motion on top of it (an ooze's or a slime's wobble, `wobble`), sitting when still on a seat (`Sitting`), then an
//! action (`action`, from the owner's `common::Acting`) taking the arms and
//! trunk while the legs keep walking, what the server says they are busy at
//! (`Doing`), breathing (`common::Breathing`), swimming in deep water (`afloat`), a swan's or a wyrm's own poses (`swan`, `wyrm`), a flyer's
//! height and wing beats (`flight`), a flinch when harmed, and instead of all of
//! them sleeping curled up (`slumber`) or lying in bed and getting up from it (`abed`). What nothing draws isn't
//! written into its joints (`off_screen`).

mod queries;

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::Frozen;
use super::abed::abed;
use super::action::{
    Flinching, Shaking, Sitting, act, breath_pose, casting, doing, flinch_pose, on_seat, seated,
    shake_pose,
};
use super::afloat::{InWater, float, out_of_depth};
use super::flight::{Beat, fly};
use super::folded::steady;
use super::footfall::came_down;
use super::gait::{Body, sneak, walk};
use super::idle::idle;
use super::off_screen::OffScreen;
use super::posture::carry;
use super::slumber::slumber;
use super::stride::Walker;
use super::swan::{Swan, swan, wing_beating};
use super::wobble::wobble;
use super::wyrm;
use crate::common::{Footfall, GameView, Lying, Preferences};
use crate::view3d::{MODEL_SCALE, ModelJoint};
use queries::{Anchors, Joints, Owners, Seats, Sneakers, Views, alive};
use shared::ability::Ability;
use shared::clearance::swims_in;
use shared::creature::CreatureKind;

/// Leg lengths a second a frozen walker paces at unless asked.
pub(super) const FROZEN_PACE: f32 = 1.5;

#[allow(clippy::too_many_arguments, reason = "a Bevy system's queries")]
pub(super) fn animate(
    mut commands: Commands,
    time: Res<Time>,
    preferences: Res<Preferences>,
    frozen: Res<Frozen>,
    (dungeon, view_state): Seats,
    (sneaking, players, sneakers): Sneakers,
    off_screen: OffScreen,
    views: Views,
    lying: Query<(), With<Lying>>,
    owners: Owners,
    mut anchors: Anchors,
    mut joints: Joints,
    mut footfalls: MessageWriter<Footfall>,
) {
    if frozen.off {
        return;
    }
    let seconds = time.delta_secs();
    let now = time.elapsed_secs();
    let still = preferences.graphics.reduce_motion;
    let inside = *view_state.get() == GameView::Dungeon;
    for (entity, anchor, child_of, turned, walker, sitting) in &mut anchors {
        let Some(model) = anchor.model() else {
            continue;
        };
        let Ok((view, placed)) = views.get(child_of.parent()) else {
            continue;
        };
        if lying.contains(view.owner) {
            continue;
        }
        let (Some(mut walker), Some(mut sitting)) = (walker, sitting) else {
            let seed = (entity.index_u32() as f32 * 0.618_034).fract() * TAU;
            commands
                .entity(entity)
                .insert((Walker::new(seed), Sitting::default()));
            continue;
        };
        let rig = &model.0.rig;
        let body = Body::of(rig);
        let count = rig.joints.len();
        let angle = 2.0 * turned.rotation.y.atan2(turned.rotation.w);
        walker.wave = body.wave;
        match frozen.phase {
            Some(phase) => walker.freeze(phase, frozen.pace.unwrap_or(FROZEN_PACE)),
            None => walker.advance(
                placed.translation,
                angle,
                MODEL_SCALE,
                body.reach,
                seconds,
                still,
            ),
        }
        let sneaks = match players.contains(view.owner) {
            true => sneaking.0,
            false => sneakers.contains(view.owner),
        };
        match frozen.sneak {
            Some(held) => walker.sneak = f32::from(u8::from(held)),
            None => walker.sneak_towards(sneaks, seconds),
        }
        let before = std::mem::take(&mut walker.legs);
        let mut legs = before.clone();
        let mut pose = walk(&body, count, &walker, &mut legs);
        if came_down(&body, &before, &legs, walker.moving, walker.aloft) {
            footfalls.write(Footfall { owner: view.owner });
        }
        walker.legs = legs;
        sneak(&mut pose, &body, rig, walker.sneak);
        if !still && frozen.phase.is_none() {
            let weight = 1.0 - 0.8 * walker.moving;
            pose = pose.and(&idle(&body, count, now, walker.seed, weight));
        }
        let mut flying = false;
        // How little its limbs are taken by anything but walking.
        let mut free = 1.0 - walker.sneak;
        // An ooze's or a slime's wobble, on its root joint's scale.
        let squash = match body.jelly && !still {
            true => wobble(&walker, now, frozen.phase.is_none()),
            false => Vec3::ONE,
        };
        if let Ok((
            acting,
            cast,
            other,
            (flinching, shaking, flies, busking, _, _, gripping),
            (busy, breathing),
            at,
        )) = owners.get(view.owner)
        {
            let kind = other.map(|other| other.kind);
            // Busy since anything else began: that is acted out instead.
            let busy = busy.filter(|busy| {
                acting.is_none_or(|acting| acting.started <= busy.started)
                    && cast.is_none_or(|cast| cast.begun <= busy.started)
            });
            let acting = acting.filter(|_| busy.is_none());
            let cast = cast.filter(|_| busy.is_none());
            let seat = at.is_some_and(|at| inside && on_seat(&dungeon.level, (at.x, at.y)));
            sitting.settle(seat, walker.moving, seconds);
            if sitting.0 > 0.0
                && let Some(sat) = seated(&body, rig, count)
            {
                sat.over(&mut pose, rig, sitting.weight());
                free *= 1.0 - sitting.weight();
            }
            // A spell cast since anything else begun is acted out instead.
            let cast = cast.filter(|cast| {
                acting.is_none_or(|acting| {
                    acting.ability == Ability::Magic || acting.started < cast.begun
                })
            });
            if let Some(cast) = cast
                && let at = frozen.act.map_or(now, |t| cast.begun + t)
                && let lands = acting.filter(|acting| acting.ability == Ability::Magic)
                && let Some((action, weight)) =
                    casting(cast, lands.map(|acting| acting.lands), at, &body, count)
            {
                action.over(&mut pose, rig, weight);
                free *= 1.0 - weight;
            } else if let Some(acting) = acting
                && let at = frozen.act.map_or(now, |t| acting.started + t)
                && let Some((action, weight)) = act(acting, at, &model.0.held, &body, kind, count)
            {
                action.over(&mut pose, rig, weight);
                free *= 1.0 - weight;
            }
            if let Some(busy) = busy
                && let at = frozen.act.map_or(now, |t| busy.started + t)
                && let Some((action, weight)) = doing(busy, at, &body, count)
            {
                action.over(&mut pose, rig, weight);
                free *= 1.0 - weight;
            }
            if let Some(breath) = breathing {
                let at = frozen.act.map_or(now, |t| breath.began + t);
                let (action, weight) = breath_pose(breath, at, &body, count);
                action.over(&mut pose, rig, weight);
                free *= 1.0 - weight;
            }
            if let Some(bones) = wyrm::Bones::of(rig) {
                let about = wyrm::About {
                    acting,
                    harmed: flinching.is_some_and(|flinch| now - flinch.0 < seconds * 2.0),
                    gripping,
                    prey: wyrm::before(
                        (placed.translation, angle),
                        alive(&views, &owners, &lying, &players),
                    ),
                    seconds,
                    now,
                    act: frozen.act,
                    still,
                };
                wyrm::takes(&mut walker, &about);
                wyrm::pose(&mut pose, &bones, &walker);
            }
            let seed = walker.seed;
            let beat = Beat {
                seconds,
                now,
                seed,
                still,
                free: free.clamp(0.0, 1.0),
            };
            if kind == Some(CreatureKind::MuteSwan) {
                let on = Swan {
                    on_water: at.is_some_and(|at| inside && swims_in(&dungeon.level, at.x, at.y)),
                    busking,
                    striking: wing_beating(acting, frozen.act, now),
                    seconds,
                    now,
                };
                swan(&mut pose, rig, &mut walker, on);
            } else if !body.swims && !body.floating {
                let deep = inside
                    && flies.is_none()
                    && at.is_some_and(|at| {
                        let deep = |[x, y]: [i64; 2]| out_of_depth(&dungeon.level, x, y);
                        match rig.wyrm {
                            true => wyrm::along([at.x, at.y], angle).into_iter().all(deep),
                            false => deep([at.x, at.y]),
                        }
                    });
                let water = InWater { deep, seconds, now };
                free *= 1.0 - float(&mut pose, (rig, &body), &mut walker, water, free.max(0.0));
            }
            steady(&mut pose, rig);
            fly(&mut pose, rig, flies.map(|f| f.0), &mut walker.aloft, beat);
            flying = flies.is_some();
            if let Some(&Flinching(since)) = flinching
                && let Some((flinch, weight)) = flinch_pose(&body, count, now - since)
            {
                flinch.over(&mut pose, rig, weight);
            }
            // A critical hit's shake, on top; none under Reduce Motion.
            if !still
                && let Some(&Shaking(since)) = shaking
                && let Some((shake, weight)) = shake_pose(&body, count, now - since)
            {
                shake.over(&mut pose, rig, weight);
            }
        }
        // A flyer's joints say how high it is (`view3d::Aloft`), and so whether
        // it is in view.
        if !flying && off_screen.has(entity) {
            continue;
        }
        carry(&mut pose, &body, rig, free.clamp(0.0, 1.0));
        if let Ok((.., (.., asleep, _), _, _)) = owners.get(view.owner) {
            let clock = (seconds, now, still);
            slumber(&mut pose, (rig, &body), &mut walker.asleep, asleep, clock);
        }
        if let Ok((.., (.., Some(bed), _, _), _, Some(at))) = owners.get(view.owner)
            && let Some(lying) = abed(&pose, (rig, &body), bed, (angle, (at.x, at.y)))
        {
            pose = lying;
        }
        for &joint in anchor.joints() {
            let Ok((ModelJoint(at), mut transform)) = joints.get_mut(joint) else {
                continue;
            };
            let Some(&turn) = pose.turns.get(*at) else {
                continue;
            };
            let mut place = rig.rest_local(*at);
            let root = rig.joints[*at].parent.is_none();
            if root {
                place += pose.lift;
            }
            transform.scale = if root { squash } else { Vec3::ONE };
            transform.translation = place;
            transform.rotation = turn;
        }
    }
}
