//! Clubs, one piece thickening to the striking end (`Build::Thickened`): a
//! plain swell, a knobkerrie's ball, a patu's paddle, a gunstock club's or
//! crowbar's crook, a sap's lead in leather, a kanabō's studs. The knobs and
//! the waddy's paddle were the ranged throwing clubs' (ranged weapons plan PR 3).

use bevy::prelude::*;
use shared::blunt::{BluntForm, Head};

use super::super::ranged::model::{Model, Stuff};
use super::haft::{haft, haft_radius};
use super::maces::top_spike;
use super::shapes::{prism, radius_of, sides, spikes, studs};

/// A club from y = 0 (its butt) to its tip.
pub(super) fn club(model: &mut Model, form: &BluntForm) {
    let handle = f32::from(form.handle).max(60.0);
    let long = f32::from(form.head).max(30.0);
    let grip = haft_radius(form);
    // A little larger than life, as maces' heads are.
    let radius = (radius_of(form.girth) * 1.3).max(grip * 1.4);
    let tip = handle + long;
    // Saps are leather over lead, so the grip is leather too.
    let stuff = if form.head_kind == Head::Sap {
        Stuff::Leather
    } else {
        Stuff::Second
    };
    haft(model, form, stuff, 0.0, handle);
    let end = match form.head_kind {
        Head::Knob => {
            let knob = radius.min(long * 0.6);
            let neck = [(handle - 5.0, grip), (tip - knob, grip * 0.9)];
            prism(model, Stuff::Main, 0.0, &neck, sides(form.section));
            let centre = Vec3::new(0.0, tip - knob, 0.0);
            model.ball(Stuff::Main, centre, Vec3::splat(knob));
            if form.spikes {
                spikes(model, Stuff::Metal, centre, knob, knob * 0.4);
            }
            tip
        }
        Head::Paddle => {
            let path = [
                (Vec2::new(0.0, handle - 5.0), grip, grip),
                (
                    Vec2::new(0.0, handle + long * 0.35),
                    radius * 1.4,
                    grip * 0.8,
                ),
                (Vec2::new(0.0, tip - long * 0.15), radius * 1.6, grip * 0.6),
                (Vec2::new(0.0, tip), radius * 0.6, grip * 0.4),
            ];
            model.slab(Stuff::Main, &path);
            tip
        }
        Head::Crook => crook(model, form, handle, long, grip, radius),
        Head::Sap => {
            let bag = [
                (handle - 5.0, grip),
                (handle + long * 0.3, radius),
                (tip - long * 0.15, radius * 1.05),
                (tip, radius * 0.5),
            ];
            prism(model, Stuff::Leather, 0.0, &bag, 10);
            tip
        }
        Head::Studded => {
            let body = [
                (handle - 5.0, grip),
                (handle + long * 0.2, radius * 0.85),
                (tip, radius),
            ];
            prism(model, Stuff::Main, 0.0, &body, 8);
            studs(
                model,
                Stuff::Metal,
                handle + long * 0.25,
                tip - 10.0,
                radius,
            );
            tip
        }
        _ => {
            let swell = [
                (handle - 5.0, grip),
                (handle + long * 0.6, radius),
                (tip - long * 0.1, radius * 0.95),
                (tip, radius * 0.6),
            ];
            prism(model, Stuff::Main, 0.0, &swell, sides(form.section));
            if form.spikes {
                let centre = Vec3::new(0.0, tip - long * 0.3, 0.0);
                spikes(model, Stuff::Metal, centre, radius * 0.9, radius * 0.4);
            }
            tip
        }
    };
    top_spike(model, form.top, end, radius);
}

/// A crook: the end bent over to the right, a flat stock with a corner, or a
/// crowbar's claw. Returns the top.
fn crook(
    model: &mut Model,
    form: &BluntForm,
    handle: f32,
    long: f32,
    grip: f32,
    radius: f32,
) -> f32 {
    let bend = long * 0.45;
    let path = [
        (Vec2::new(0.0, handle - 5.0), grip, grip),
        (
            Vec2::new(0.0, handle + long * 0.55),
            radius * 0.9,
            grip * 0.9,
        ),
        (
            Vec2::new(bend * 0.3, handle + long * 0.85),
            radius,
            grip * 0.9,
        ),
        (Vec2::new(bend, handle + long), radius * 0.8, grip * 0.8),
    ];
    let stuff = if form.head_material == form.haft_material {
        Stuff::Second
    } else {
        Stuff::Main
    };
    model.slab(stuff, &path);
    if form.spikes {
        let at = Vec3::new(bend * 0.4, handle + long * 0.8, 0.0);
        model.cone(
            Stuff::Metal,
            at,
            at + Vec3::new(-radius * 1.2, 0.0, 0.0),
            radius * 0.3,
        );
    }
    handle + long
}
