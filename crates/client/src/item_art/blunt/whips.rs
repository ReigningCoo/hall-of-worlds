//! Whips (`Build::Lash`): a handle and its lash coiled beside it, many tails
//! hanging from it, a crop's short tab, or a chain whip's rods folded.

use bevy::prelude::*;
use shared::blunt::{BluntForm, Head};

use super::super::ranged::model::{Model, Stuff};
use super::haft::{haft, haft_radius};
use super::shapes::{coil, radius_of};

/// A whip from y = 0 (its butt) to its handle's top, the lash beside it.
pub(super) fn whip(model: &mut Model, form: &BluntForm) {
    let handle = f32::from(form.handle).max(100.0);
    let lash = f32::from(form.head).max(30.0);
    let grip = haft_radius(form);
    let thick = radius_of(form.girth).clamp(1.5, grip * 0.8);
    haft(model, form, Stuff::Second, 0.0, handle);
    let top = Vec3::new(0.0, handle, 0.0);
    if form.head_kind == Head::Rods {
        rods(model, form, handle, lash, grip);
    } else if form.tails > 1 {
        tails(model, form, top, lash, thick);
    } else if lash < 300.0 {
        // A crop's tab: a short taper ending in a flat loop of leather.
        let end = top + Vec3::Y * lash;
        model.tube(Stuff::Main, &[(top, thick), (end, thick * 0.7)]);
        let tab = [
            (end.truncate(), 2.0, 9.0),
            ((end + Vec3::Y * 30.0).truncate(), 2.0, 9.0),
        ];
        model.slab(Stuff::Leather, &tab);
    } else {
        // Coiled beside the handle: a coil a turn for each metre and a half,
        // joined to the handle's top by the thong.
        let radius = (handle * 0.35).clamp(70.0, 160.0);
        let centre = Vec3::new(grip + radius * 1.1, handle * 0.5, 0.0);
        let turns = (lash / 1500.0).clamp(1.0, 4.0) as u8;
        coil(model, Stuff::Main, centre, radius, thick, turns);
        let into = centre + Vec3::new(-radius * 0.7, radius * 0.7, 0.0);
        let over = top + Vec3::new(radius * 0.3, radius * 0.3, 0.0);
        model.tube(
            Stuff::Main,
            &[(top, thick * 1.2), (over, thick), (into, thick)],
        );
    }
}

/// Several tails hanging up from the handle's top, fanned a little, with a
/// knot or spike at each end for a knout.
fn tails(model: &mut Model, form: &BluntForm, top: Vec3, lash: f32, thick: f32) {
    let count = form.tails;
    let spread = 0.35;
    for at in 0..count {
        let share = if count == 1 {
            0.0
        } else {
            f32::from(at) / f32::from(count - 1) - 0.5
        };
        let angle = share * spread;
        let end = top + Vec3::new(angle.sin(), angle.cos(), 0.0) * lash;
        let bend = top + (end - top) * 0.5 + Vec3::X * share * lash * 0.08;
        model.tube(
            Stuff::Main,
            &[(top, thick), (bend, thick), (end, thick * 0.8)],
        );
        if form.spikes {
            model.ball(Stuff::Metal, end, Vec3::splat(thick * 2.5));
        }
    }
    let binding = [
        (top - Vec3::Y * 10.0, thick * 3.0),
        (top + Vec3::Y * 15.0, thick * 2.5),
    ];
    model.tube(Stuff::String, &binding);
}

/// A chain whip's rods, joined by rings, folded back and forth in a pile
/// beside the handle.
fn rods(model: &mut Model, form: &BluntForm, handle: f32, lash: f32, grip: f32) {
    let count = form.sections.max(3);
    let rod = lash / f32::from(count);
    let step = (handle * 0.8 / f32::from(count)).max(10.0);
    let mut at = Vec3::new(grip * 2.0, handle, 0.0);
    for fold in 0..count {
        let across = if fold % 2 == 0 { rod } else { -rod };
        let next = at + Vec3::new(across, -step, 0.0);
        model.bar(Stuff::Main, at, next, 3.5);
        model.hoop(Stuff::Metal, next, 5.0, 1.5, 1.5);
        at = next;
    }
    // A dart on the end.
    model.cone(Stuff::Metal, at, at - Vec3::Y * 60.0, 7.0);
}
