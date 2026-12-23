//! A tail from the base of the back: where it runs, from its root to its tip, and how
//! thick it is along it, by its shape.

use std::f32::consts::TAU;

use bevy::prelude::*;
use shared::body::{Ears, Feet, Layout, Role, Tail, Wings};

use super::trunk::{self, Axes};
use super::{Triangle, blob, limb};

/// How much longer a tuft is than it is wide.
const TUFT: f32 = 2.2;

/// A tail from the base of the back, out behind and curving down, kept off the ground.
pub(super) fn tail(triangles: &mut Vec<Triangle>, layout: &Layout, length: f32) {
    let path = tail_path(layout, length);
    if layout.parts.tail_shape == Tail::Curled {
        limb(triangles, &curl(&path, length));
        return;
    }
    match layout.parts.tail_shape {
        Tail::Cat => limb(triangles, &rounded(&path)),
        _ => limb(triangles, &path),
    }
    if layout.parts.tail_shape == Tail::Tufted {
        let (end, _) = path[3];
        blob(triangles, end, Vec3::new(1.0, TUFT, 1.0) * length * 0.06);
    }
    if layout.parts.sting {
        sting(triangles, &path);
    }
}

/// A path through the same points in a curve.
fn rounded(path: &[(Vec3, f32); 4]) -> Vec<(Vec3, f32)> {
    const STEPS: usize = 3;
    let at = |i: isize| path[i.clamp(0, 3) as usize];
    let mut round: Vec<_> = (0..3isize)
        .flat_map(|i| (0..STEPS).map(move |step| (i, step as f32 / STEPS as f32)))
        .map(|(i, t)| {
            let [a, b, c, d] = [i - 1, i, i + 1, i + 2].map(at);
            let place = (b.0 * 2.0
                + (c.0 - a.0) * t
                + (a.0 * 2.0 - b.0 * 5.0 + c.0 * 4.0 - d.0) * t * t
                + (b.0 * 3.0 - a.0 - c.0 * 3.0 + d.0) * t * t * t)
                * 0.5;
            (place, b.1 + (c.1 - b.1) * t)
        })
        .collect();
    round.push(path[3]);
    round
}

/// A pig's tail: out from the rump, once round in a curl to one side, and down.
fn curl(path: &[(Vec3, f32); 4], length: f32) -> Vec<(Vec3, f32)> {
    const TURNS: usize = 7;
    let ((root, thick), (out, slim)) = (path[0], path[1]);
    let round = length * 0.11;
    let mut curl = vec![(root, thick), (out, slim)];
    curl.extend((1..=TURNS).map(|at| {
        let t = at as f32 / TURNS as f32;
        let (sin, cos) = (t * TAU).sin_cos();
        let on = Vec3::new(t * round * 1.1, (cos - 1.0) * round, -sin * round);
        (out + on, slim * (1.0 - 0.6 * t))
    }));
    curl
}

/// A scorpion's sting at the tip of its tail: a bulb, and a barb curving on from it.
fn sting(triangles: &mut Vec<Triangle>, path: &[(Vec3, f32); 4]) {
    let (end, radius) = path[3];
    let on = (end - path[2].0).normalize_or(Vec3::Z);
    blob(triangles, end, Vec3::splat(radius * 1.4));
    let barb = end + on * radius * 2.6 - Vec3::Y * radius * 1.2;
    limb(triangles, &[(end, radius * 0.6), (barb, 2.0)]);
}

/// Where a tail this long runs, from its root to its tip, and how thick it is there.
pub(in crate::item_art) fn tail_path(layout: &Layout, length: f32) -> [(Vec3, f32); 4] {
    if layout.parts.wings == Wings::Folded {
        return super::birds::tail_path(layout, length);
    }
    let f = |value: i32| value as f32;
    // Behind the hips, whichever way the back leans; high on the rump of a level back,
    // where it hangs nearly straight down.
    let deep = f(layout.spine.hips.half.1);
    let level = layout.spine.pitch >= 45;
    // A fox's or a wolf's, not a yak's or a rabbit's.
    let brush = layout.parts.tail_shape == Tail::Bushy
        && layout.parts.feet == Feet::Digitigrade
        && layout.parts.ear_shape != Ears::Long;
    // From the end of an abdomen, if it has one.
    let behind = f(layout.parts.abdomen) * 0.95;
    let axes = Axes::of(layout);
    let base = if super::skin::is_animal(layout) {
        // High on the round of the rump, at the end of the croup; a rabbit's low.
        let high = 1.0 - super::skin::climbs(layout);
        let rings = &layout.spine.rings;
        let (tip, full) = (rings[0], trunk::ring_at(rings, f(rings[1].along)));
        let deep = f(full.belly + full.back) / 2.0;
        let middle =
            trunk::middle_of(&axes, &tip).lerp(trunk::middle_of(&axes, &full), 0.15 + 0.15 * high);
        middle - axes.front * deep * 0.5 * high
    } else if level && layout.parts.abdomen == 0 {
        // At the rump's tip, where the trunk's outline begins.
        trunk::middle_of(&axes, &layout.spine.rings[0])
    } else {
        axes.at(-behind) - Vec3::Z * deep * 0.8
            + if level {
                Vec3::Y * deep * 0.5
            } else {
                Vec3::ZERO
            }
    };
    // Down is negative for a sting curling up over the back, ending forwards.
    let tail_shape = layout.parts.tail_shape;
    let thin = tail_shape == Tail::Thin;
    let shape = if layout.parts.sting {
        [(-0.3, 0.25), (-0.7, 0.2), (-0.8, -0.1)]
    } else if level && tail_shape == Tail::Cat {
        // Hanging low in a curve, its tip turning up and back.
        [(0.3, 0.2), (0.62, 0.38), (0.62, 0.68)]
    } else if level && tail_shape == Tail::Reptile {
        // Trailing straight back, sinking to the ground.
        [(0.04, 0.3), (0.08, 0.65), (0.1, 1.0)]
    } else if level && brush {
        // Hanging, held out behind the hocks.
        [(0.2, 0.24), (0.5, 0.42), (0.77, 0.55)]
    } else if level && tail_shape == Tail::Bushy {
        // Hanging, a little out from the hocks.
        [(0.25, 0.2), (0.6, 0.28), (0.92, 0.32)]
    } else if level && tail_shape == Tail::Curled {
        // Short of its length by its curl.
        [(0.02, 0.2), (0.12, 0.38), (0.28, 0.45)]
    } else if super::skin::is_animal(layout) && (thin || layout.parts.tail_hair > 0) {
        // Over the croup and straight down behind the hams.
        [(0.07, 0.13), (0.5, 0.21), (0.97, 0.22)]
    } else if level {
        [(0.15, 0.25), (0.55, 0.35), (0.95, 0.4)]
    } else if super::skin::is_person(layout) {
        // Held out behind to balance, high enough not to hang into sight between the
        // legs from in front.
        [(0.01, 0.35), (0.03, 0.72), (0.06, 1.0)]
    } else {
        [(0.25, 0.35), (0.45, 0.75), (0.5, 1.0)]
    };
    let thigh = layout
        .limbs()
        .find(|limb| matches!(limb.role, Role::Leg | Role::Hindleg))
        .and_then(|limb| limb.bones[0])
        .map_or(f(layout.spine.hips.half.0) * 0.5, |bone| f(bone.radius));
    let thick = thigh * 0.55;
    // A tuft hangs below the tip it is on.
    let tufted = f32::from(u8::from(tail_shape == Tail::Tufted));
    let lowest = 30.0 + tufted * length * 0.06 * TUFT;
    let along = |down: f32, back: f32| {
        let p = base + Vec3::new(0.0, -length * down, -length * back);
        Vec3::new(p.x, p.y.max(lowest), p.z)
    };
    // Its thickness at the root and down it, by its shape.
    let [root, first, second, tip] = match tail_shape {
        // A scorpion's tail, segments as wide as a third of its body, a bulb at the tip.
        _ if layout.parts.sting => {
            let wide = f(layout.spine.chest.half.0) * 0.4;
            [wide, wide * 0.85, wide * 0.75, wide * 0.7]
        }
        // A bull's on a people, as stout as its body where it leaves it.
        Tail::Tufted if super::skin::is_person(layout) => {
            [thick * 0.85, thick * 0.55, thick * 0.32, 7.0]
        }
        Tail::Plain => [thick, thick * 0.7, thick * 0.4, 8.0],
        Tail::Bushy if brush => [thick * 0.9, thick * 1.6, thick * 1.5, thick * 0.25],
        Tail::Bushy => [thick * 0.9, thick * 1.35, thick * 1.2, thick * 0.45],
        Tail::Cat => [thick * 0.55, thick * 0.5, thick * 0.45, thick * 0.35],
        // As thick as the rump where it leaves it.
        Tail::Reptile => {
            let rump = f(layout.spine.rings[0].half).max(thick) * 0.9;
            [rump, rump * 0.6, rump * 0.35, 10.0]
        }
        Tail::Thin | Tail::Curled | Tail::Tufted | Tail::Fan | Tail::Sickle => {
            [thick * 0.5, thick * 0.35, thick * 0.28, 6.0]
        }
    };
    [
        (base, root),
        (along(shape[0].0, shape[0].1), first),
        (along(shape[1].0, shape[1].1), second),
        (along(shape[2].0, shape[2].1), tip),
    ]
}
