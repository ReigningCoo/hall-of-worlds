//! Heads on a join (`Build::Joined`: flails, nunchaku, sectional staves, the
//! threshing flail) hanging beside their handle as they are carried, and
//! weights on a cord (`Build::Cord`) coiled between them.

use bevy::prelude::*;
use shared::blunt::{BluntForm, Head, Join};

use super::super::ranged::model::{Model, Stuff};
use super::haft::{haft, haft_radius};
use super::shapes::{chain, coil, prism, radius_of, sides, spikes};

/// What a join or cord is drawn in.
fn join_stuff(join: Join) -> Stuff {
    match join {
        Join::Chain | Join::Rings => Stuff::Metal,
        Join::Thong => Stuff::Leather,
        Join::Rope | Join::None => Stuff::String,
    }
}

/// A join from one point to another: links for a chain, a cord otherwise,
/// a pair of rings for rings.
fn join(model: &mut Model, kind: Join, from: Vec3, to: Vec3, thick: f32) {
    match kind {
        Join::Chain => chain(model, Stuff::Metal, from, to, thick.clamp(3.0, 8.0)),
        Join::Rings => {
            let middle = (from + to) / 2.0;
            let ring = from.distance(to).max(20.0) / 4.0;
            for at in [-1.0, 1.0] {
                let centre = middle + (to - from) * 0.2 * at;
                model.hoop(Stuff::Metal, centre, ring, 2.5, 2.5);
            }
        }
        other => model.bar(join_stuff(other), from, to, (thick / 2.0).clamp(1.5, 5.0)),
    }
}

/// A flail from y = 0 (its butt) to its handle's top, its heads hanging to
/// the right on their joins.
pub(super) fn flail(model: &mut Model, form: &BluntForm) {
    let handle = f32::from(form.handle).max(150.0);
    let head = f32::from(form.head).max(50.0);
    let grip = haft_radius(form);
    haft(model, form, Stuff::Second, 0.0, handle);
    let top = Vec3::new(0.0, handle, 0.0);
    let cord = f32::from(form.thickness).min(10.0);
    if form.head_kind == Head::Stick {
        // Pieces side by side, each joined to the last at alternate ends.
        let pieces = form.sections.max(2) - 1;
        let piece = head / f32::from(pieces);
        let gap = grip * 3.0;
        let mut joined = top;
        for at in 1..=pieces {
            let x = gap * f32::from(at);
            let up = at % 2 == 1;
            let (from, to) = (handle - piece, handle);
            let path = [(from, grip), (to, grip)];
            prism(model, Stuff::Main, x, &path, sides(form.section));
            let end = Vec3::new(x, if up { to } else { from }, 0.0);
            let lift = if up { gap } else { -gap };
            let bend = (joined + end) / 2.0 + Vec3::Y * lift;
            join(model, form.join, joined, bend, cord);
            join(model, form.join, bend, end, cord);
            joined = Vec3::new(x, if up { from } else { to }, 0.0);
        }
        return;
    }
    // Balls or weights on their joins, hanging side by side.
    let radius = (radius_of(form.girth) * 1.3)
        .max(grip * 2.0)
        .min(head / 2.0);
    let drop = (head - radius * 2.0).max(60.0);
    let tails = form.tails.max(1);
    for at in 0..tails {
        let x = radius * (1.6 + 2.3 * f32::from(at));
        let hang = top + Vec3::new(x, -drop + 20.0 * f32::from(at % 2), 0.0);
        let over = top + Vec3::new(x * 0.6, radius * 0.8, 0.0);
        join(model, form.join, top, over, cord);
        join(model, form.join, over, hang, cord);
        weight(model, form.head_kind, hang - Vec3::Y * radius, radius);
    }
    // A cap on the handle's top, where the join is fixed.
    let cap = [(handle - 25.0, grip * 1.1), (handle + 5.0, grip * 1.1)];
    prism(model, Stuff::Metal, 0.0, &cap, 10);
}

/// A weight by its head's kind, its middle at `centre`.
fn weight(model: &mut Model, kind: Head, centre: Vec3, radius: f32) {
    match kind {
        Head::Dart => {
            let base = centre + Vec3::Y * radius;
            model.cone(
                Stuff::Metal,
                base,
                centre - Vec3::Y * radius * 2.0,
                radius * 0.5,
            );
        }
        Head::SpikedBall => {
            model.ball(Stuff::Main, centre, Vec3::splat(radius));
            spikes(model, Stuff::Metal, centre, radius, radius * 0.5);
        }
        Head::Weight | Head::Knob => model.ball(Stuff::Main, centre, Vec3::splat(radius)),
        _ => {
            let block = Vec3::new(radius * 0.7, radius, radius * 0.7);
            model.block(Stuff::Main, centre, block);
        }
    }
}

/// A cord weapon: its cord coiled in the middle and its weights hanging below
/// it, one each side.
pub(super) fn cord(model: &mut Model, form: &BluntForm) {
    let cord = f32::from(form.thickness).clamp(3.0, 10.0);
    let radius = radius_of(form.girth).clamp(8.0, 60.0);
    let loop_radius = 70.0;
    let turns = (f32::from(form.handle) / 1500.0).clamp(1.0, 4.0) as u8;
    let stuff = join_stuff(form.join);
    coil(model, stuff, Vec3::ZERO, loop_radius, cord / 2.0, turns);
    let tails = form.tails.clamp(1, 2);
    for side in 0..2u8 {
        let x = if side == 0 { -1.0 } else { 1.0 };
        let from = Vec3::new(x * loop_radius * 0.7, -loop_radius * 0.7, 0.0);
        let end = from + Vec3::new(x * 20.0, -90.0, 0.0);
        model.bar(stuff, from, end, cord / 2.0);
        if side < tails {
            weight(model, form.head_kind, end - Vec3::Y * radius, radius);
        } else {
            // The other end's loop for the hand.
            model.hoop(stuff, end - Vec3::Y * 15.0, 15.0, cord / 2.0, cord / 2.0);
        }
    }
}
