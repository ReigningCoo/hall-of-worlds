//! A hide folded in half along its spine, hair, fur, fleece or scales up in
//! the animal's own coat, the pale flesh side showing at its edge and at one
//! turned-over leg.

use bevy::prelude::*;
use shared::herb::Rgb;

use super::super::herb::kit::{Kit, wobble};
use super::colour::mix;
use super::{ButcheredLook, Coat};

/// How thick the hide is drawn.
const THICK: f32 = 0.05;

/// Draws a hide.
pub(super) fn draw(kit: &mut Kit, look: &ButcheredLook, coat: Coat) {
    let colour = |Rgb(r, g, b): Rgb| Color::srgb_u8(r, g, b);
    let flesh = kit.material(colour(mix(look.tint, Rgb(240, 226, 206), 0.75)), false);
    let hair = kit.material(colour(look.coat), false);
    // The flesh side a little larger and lower, so it shows round the edge.
    shape(kit, &flesh, -0.03, 1.04);
    shape(kit, &hair, 0.0, 1.0);
    // The front right leg turned over, its flesh side up.
    let flap = Vec3::new(0.55, THICK * 1.6, 0.4);
    kit.blob(&flesh, flap, Vec3::new(0.24, THICK * 0.6, 0.13), (0.6, 0.0));
    texture(kit, look.coat, coat);
}

/// The folded hide's outline, at height `y`: half its body from the fold
/// (along x, at z 0) out, a hind leg, half its neck and its tail, and the
/// rounded fold.
fn shape(kit: &mut Kit, paint: &Handle<StandardMaterial>, y: f32, size: f32) {
    let flat = |x: f32, z: f32| Vec3::new(x * size, THICK, z * size);
    kit.blob(
        paint,
        Vec3::new(0.0, y, 0.3 * size),
        flat(0.92, 0.32),
        (0.0, 0.0),
    );
    kit.blob(
        paint,
        Vec3::new(-0.7, y, 0.55) * size,
        flat(0.38, 0.15),
        (0.7, 0.0),
    );
    kit.blob(
        paint,
        Vec3::new(-0.95, y, 0.14) * size,
        flat(0.28, 0.14),
        (0.0, 0.0),
    );
    kit.blob(
        paint,
        Vec3::new(1.0, y, 0.06) * size,
        flat(0.22, 0.06),
        (0.0, 0.0),
    );
    let fold = Vec3::new(0.0, y, 0.02 * size);
    kit.rod(
        paint,
        fold - Vec3::X * 0.85 * size,
        fold + Vec3::X * 0.85 * size,
        THICK,
    );
}

/// The outer side's look: streaks of hair, tufts of fur, curls of fleece or
/// rows of scales, in shades of the coat.
fn texture(kit: &mut Kit, coat_colour: Rgb, coat: Coat) {
    let darker = kit.material(Color::from(shade(coat_colour, Rgb(0, 0, 0), 0.25)), false);
    let lighter = kit.material(
        Color::from(shade(coat_colour, Rgb(255, 255, 255), 0.25)),
        false,
    );
    let (count, size, height) = match coat {
        Coat::Hair => (8, Vec3::new(0.22, 0.01, 0.03), 0.0),
        Coat::Fur => (22, Vec3::new(0.16, 0.05, 0.07), 0.03),
        Coat::Fleece => (30, Vec3::new(0.09, 0.07, 0.09), 0.05),
        Coat::Scales => (36, Vec3::new(0.06, 0.01, 0.04), 0.0),
    };
    for n in 0..count {
        let (x, z) = if coat == Coat::Scales {
            // A grid of scales along the back.
            ((n % 9) as f32 * 0.18 - 0.72, (n / 9) as f32 * 0.13 + 0.08)
        } else {
            (wobble(n, 2, 1) * 0.75, 0.3 + wobble(n, 2, 2) * 0.24)
        };
        let paint = if n % 2 == 0 { &darker } else { &lighter };
        let at = Vec3::new(x, THICK + height, z);
        let yaw = if coat == Coat::Scales {
            0.78
        } else {
            wobble(n, 2, 3) * 0.4
        };
        kit.blob(paint, at, size, (yaw, 0.0));
    }
}

/// A colour moved `share` towards `other`, as linear sRGB for Bevy.
fn shade(colour: Rgb, other: Rgb, share: f32) -> Srgba {
    let Rgb(r, g, b) = mix(colour, other, share);
    Srgba::rgb_u8(r, g, b)
}
