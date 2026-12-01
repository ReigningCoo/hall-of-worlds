//! Weapons on the hand (`Build::Hand`): a bar across the knuckles with a ring
//! for each finger and a grip across the palm, spiked or not;
//! the cestus's wraps.

use bevy::prelude::*;
use shared::blunt::{BluntForm, Head};

use super::super::ranged::model::{Model, Stuff};

/// A knuckleduster seen from the front, the bar along the top, or a cestus:
/// leather wound round the hand, its knuckles plated or studded.
pub(super) fn fist(model: &mut Model, form: &BluntForm) {
    let wide = f32::from(form.head).max(70.0);
    let half = wide / 2.0;
    if form.head_kind == Head::Wraps {
        wraps(model, form, half);
        return;
    }
    let bar = (f32::from(form.thickness) / 2.0).clamp(4.0, 10.0);
    // The bar over the knuckles, a little arched.
    let top = [
        (Vec2::new(-half, 0.0), bar, bar),
        (Vec2::new(0.0, 6.0), bar, bar),
        (Vec2::new(half, 0.0), bar, bar),
    ];
    model.slab(Stuff::Main, &top);
    // A ring for each finger, under it.
    let ring = (half / 4.0 - 2.0).max(8.0);
    for finger in 0..4 {
        let x = -half + ring + 2.0 + finger as f32 * (wide - 2.0 * ring - 4.0) / 3.0;
        model.hoop(
            Stuff::Main,
            Vec3::new(x, -ring - bar * 0.6, 0.0),
            ring,
            2.5,
            bar * 0.8,
        );
    }
    // The grip across the palm, below the rings.
    let palm = -ring * 2.0 - bar * 1.5;
    let grip = [
        (Vec2::new(-half * 0.8, palm + 8.0), 5.0, bar),
        (Vec2::new(0.0, palm - 4.0), 6.0, bar),
        (Vec2::new(half * 0.8, palm + 8.0), 5.0, bar),
    ];
    model.slab(Stuff::Main, &grip);
    if form.spikes {
        for at in 0..4 {
            let x = -half * 0.75 + at as f32 * half * 0.5;
            let from = Vec3::new(x, bar * 0.5 + 3.0, 0.0);
            model.cone(Stuff::Metal, from, from + Vec3::Y * 22.0, bar * 0.8);
        }
    }
}

/// A cestus: thongs wound across the hand, a plate or studs over the
/// knuckles if it has them.
fn wraps(model: &mut Model, form: &BluntForm, half: f32) {
    for band in 0..6 {
        let y = -10.0 - band as f32 * 14.0;
        let slant = if band % 2 == 0 { 6.0 } else { -6.0 };
        let strip = [
            (Vec2::new(-half, y - slant), 5.0, 22.0),
            (Vec2::new(half, y + slant), 5.0, 22.0),
        ];
        model.slab(Stuff::Leather, &strip);
    }
    let plate = Vec3::new(half * 0.85, 9.0, 24.0);
    model.block(Stuff::Main, Vec3::new(0.0, 0.0, 0.0), plate);
    if form.spikes {
        for at in 0..3 {
            let from = Vec3::new(-half * 0.5 + at as f32 * half * 0.5, 8.0, 0.0);
            model.cone(Stuff::Metal, from, from + Vec3::Y * 18.0, 6.0);
        }
    }
}
