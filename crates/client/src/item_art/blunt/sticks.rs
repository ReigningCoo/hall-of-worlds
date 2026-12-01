//! Sticks and staves (`Build::Shaft`) with what may be on them: a knob or
//! crook on top, an oar's paddle, a shovel's blade, a tonfa's side handle, a
//! jitte's hook, a sai's prongs, a closed war fan.

use bevy::prelude::*;
use shared::blunt::{BluntForm, Fitting, Head};

use super::super::ranged::model::{Model, Stuff};
use super::haft::{haft, haft_radius};
use super::maces::top_spike;

/// A stick or staff from y = 0 to its tip, whatever is on it.
pub(super) fn stick(model: &mut Model, form: &BluntForm) {
    let long = f32::from(form.handle).max(80.0);
    let grip = haft_radius(form);
    // A sai or jitte is held by a wrapped grip below its guard.
    let guarded = matches!(form.head_kind, Head::Hook | Head::Prongs);
    let shaft = if guarded { Stuff::Main } else { Stuff::Second };
    haft(model, form, shaft, 0.0, long);
    let top = match form.head_kind {
        Head::Knob => {
            let knob = grip * 1.8;
            let centre = Vec3::new(0.0, long, 0.0);
            model.ball(Stuff::Main, centre, Vec3::splat(knob));
            long + knob
        }
        Head::Crook => {
            let bend = (long * 0.08).clamp(40.0, 70.0);
            let path = [
                (Vec2::new(0.0, long - 5.0), grip),
                (Vec2::new(bend * 0.2, long + bend * 0.7), grip),
                (Vec2::new(bend, long + bend), grip),
                (Vec2::new(bend * 1.8, long + bend * 0.6), grip),
                (Vec2::new(bend * 2.0, long - bend * 0.2), grip * 0.9),
            ];
            model.rod(Stuff::Second, &path);
            long + bend
        }
        Head::Paddle | Head::Spade => blade(model, form.head_kind, long, grip),
        Head::SideHandle => {
            // Out to the right a fifth of the way down, as long as a fist.
            let y = long * 0.8;
            let from = Vec3::new(0.0, y, 0.0);
            model.bar(Stuff::Second, from, from + Vec3::X * 120.0, grip * 0.85);
            let knob = from + Vec3::X * 120.0;
            model.ball(Stuff::Second, knob, Vec3::splat(grip));
            long
        }
        Head::Hook | Head::Prongs => {
            guard(model, form.head_kind, long, grip);
            long
        }
        Head::Fan => fan(model, long, grip),
        _ => long,
    };
    if form.fittings.has(Fitting::Ferrule) && form.head_kind == Head::Plain {
        let cap = [(long - 30.0, grip * 1.1), (long + 2.0, grip * 1.08)];
        super::shapes::prism(model, Stuff::Metal, 0.0, &cap, 10);
    }
    top_spike(model, form.top, top, grip);
}

/// An oar's paddle or a shovel's blade on top.
fn blade(model: &mut Model, head: Head, long: f32, grip: f32) -> f32 {
    let (wide, high, stuff) = match head {
        Head::Spade => (110.0, 280.0, Stuff::Metal),
        _ => (70.0, 0.3 * long, Stuff::Second),
    };
    let from = long - high * 0.1;
    let outline = [
        Vec2::new(-grip, from),
        Vec2::new(grip, from),
        Vec2::new(wide, from + high * 0.25),
        Vec2::new(wide, from + high * 0.9),
        Vec2::new(0.0, from + high),
        Vec2::new(-wide, from + high * 0.9),
        Vec2::new(-wide, from + high * 0.25),
    ];
    model.plate(stuff, &outline, 4.0);
    from + high
}

/// A sai's or jitte's guard at the grip's top: a sai's two prongs curving up
/// either side, a jitte's one hook.
fn guard(model: &mut Model, head: Head, long: f32, grip: f32) {
    let at = long * 0.25;
    let wrap = [(5.0, grip * 1.15), (at - 5.0, grip * 1.15)];
    super::shapes::prism(model, Stuff::Leather, 0.0, &wrap, 10);
    let sides: &[f32] = if head == Head::Prongs {
        &[-1.0, 1.0]
    } else {
        &[1.0]
    };
    for &side in sides {
        let path = [
            (Vec2::new(0.0, at), grip * 0.7),
            (Vec2::new(side * grip * 3.5, at + 10.0), grip * 0.6),
            (Vec2::new(side * grip * 4.0, at + 60.0), grip * 0.5),
            (Vec2::new(side * grip * 3.0, at + 110.0), grip * 0.3),
        ];
        model.rod(Stuff::Main, &path);
    }
    model.ball(Stuff::Main, Vec3::ZERO, Vec3::splat(grip * 1.3));
}

/// A war fan, closed: slats fanning a little wider to the top, a rivet at
/// the bottom. Returns the top.
fn fan(model: &mut Model, long: f32, grip: f32) -> f32 {
    let wide = grip * 2.5;
    let outline = [
        Vec2::new(-grip, 0.0),
        Vec2::new(grip, 0.0),
        Vec2::new(wide, long),
        Vec2::new(-wide, long),
    ];
    model.plate(Stuff::Dark, &outline, grip * 0.9);
    // The slats' edges on its face.
    let face = grip * 0.95;
    for at in [-0.5, 0.0, 0.5] {
        let from = Vec3::new(at * grip, 10.0, face);
        model.bar(
            Stuff::Metal,
            from,
            Vec3::new(at * wide, long - 4.0, face),
            1.2,
        );
    }
    model.ball(
        Stuff::Metal,
        Vec3::new(0.0, 15.0, 0.0),
        Vec3::splat(grip * 0.5),
    );
    long
}
