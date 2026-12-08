//! Every model's pose each frame, written into its joints (`view3d::ModelJoint`)
//! after `view3d` has placed and turned the tokens (`View3dSystems::Place`).
//!
//! Layers, in order: the base (standing, eased into walking by `Walker::moving`),
//! idle motion on top of it, then an action (`action`, from the owner's
//! `common::Acting`) taking the arms and trunk while the legs keep walking, and
//! a flinch when harmed.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::Frozen;
use super::action::{Flinching, SpellCast, act, casting, flinch_pose};
use super::gait::{Body, walk};
use super::idle::idle;
use super::pose::Pose;
use super::stride::Walker;
use crate::common::{Acting, Lying, Other, Preferences};
use crate::view3d::{MODEL_SCALE, ModelAnchor, ModelJoint, TokenView};
use shared::ability::Ability;

/// The models' joints, apart from the anchors and token views whose places are read.
type Joints<'w, 's> = Query<
    'w,
    's,
    (&'static ModelJoint, &'static mut Transform),
    (Without<ModelAnchor>, Without<TokenView>),
>;

/// What each model's owner is doing: acting, casting, who they are, flinching.
type Owners<'w, 's> = Query<
    'w,
    's,
    (
        Option<&'static Acting>,
        Option<&'static SpellCast>,
        Option<&'static Other>,
        Option<&'static Flinching>,
    ),
>;

/// Leg lengths a second a frozen walker paces at when none is asked for.
pub(super) const FROZEN_PACE: f32 = 1.5;

#[allow(clippy::too_many_arguments, reason = "a Bevy system's queries")]
pub(super) fn animate(
    mut commands: Commands,
    time: Res<Time>,
    preferences: Res<Preferences>,
    frozen: Res<Frozen>,
    views: Query<(&TokenView, &Transform), Without<ModelAnchor>>,
    lying: Query<(), With<Lying>>,
    owners: Owners,
    mut anchors: Query<(
        Entity,
        &ModelAnchor,
        &ChildOf,
        &Transform,
        Option<&mut Walker>,
    )>,
    mut joints: Joints,
) {
    if frozen.off {
        return;
    }
    let seconds = time.delta_secs();
    let now = time.elapsed_secs();
    let still = preferences.graphics.reduce_motion;
    for (entity, anchor, child_of, turned, walker) in &mut anchors {
        let Some(model) = anchor.model() else {
            continue;
        };
        let Ok((view, placed)) = views.get(child_of.parent()) else {
            continue;
        };
        if lying.contains(view.owner) {
            continue;
        }
        let Some(mut walker) = walker else {
            let seed = (entity.index_u32() as f32 * 0.618_034).fract() * TAU;
            commands.entity(entity).insert(Walker::new(seed));
            continue;
        };
        let rig = &model.0.rig;
        let body = Body::of(rig);
        let count = rig.joints.len();
        let angle = 2.0 * turned.rotation.y.atan2(turned.rotation.w);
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
        let mut pose = Pose::rest(count).mixed(&walk(&body, count, &walker), walker.moving);
        if !still && frozen.phase.is_none() {
            let weight = 1.0 - 0.8 * walker.moving;
            pose = pose.and(&idle(&body, count, now, walker.seed, weight));
        }
        if let Ok((acting, cast, other, flinching)) = owners.get(view.owner) {
            let kind = other.map(|other| other.kind);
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
            } else if let Some(acting) = acting
                && let at = frozen.act.map_or(now, |t| acting.started + t)
                && let Some((action, weight)) = act(acting, at, &model.0.held, &body, kind, count)
            {
                action.over(&mut pose, rig, weight);
            }
            if let Some(&Flinching(since)) = flinching
                && let Some((flinch, weight)) = flinch_pose(&body, count, now - since)
            {
                flinch.over(&mut pose, rig, weight);
            }
        }
        for &joint in anchor.joints() {
            let Ok((ModelJoint(at), mut transform)) = joints.get_mut(joint) else {
                continue;
            };
            let Some(&turn) = pose.turns.get(*at) else {
                continue;
            };
            let mut place = rig.rest_local(*at);
            if rig.joints[*at].parent.is_none() {
                place += pose.lift;
            }
            transform.translation = place;
            transform.rotation = turn;
        }
    }
}
