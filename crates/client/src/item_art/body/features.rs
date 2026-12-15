//! What a body has beyond a person's, drawn on its layout: snouts and beaks, pointed ears,
//! horns, tusks, a tail (`tail.rs`), feathers along arms that are wings, folded
//! wings and a bat's thin leather ones, and a fish's fins (`fins.rs`).

use bevy::prelude::*;
use shared::body::{Horns, Layout, Parts, Role, Side, Snout, Tail, Wings};

use super::trunk::Axes;
use super::{Triangle, blob, limb, point};

/// An abdomen and a tail, if it has them.
pub(super) fn rear(triangles: &mut Vec<Triangle>, layout: &Layout) {
    if layout.parts.abdomen > 0 {
        abdomen(triangles, layout);
        super::wing_cases::cases(triangles, layout);
    }
    // A fan of feathers or sickles is drawn with the wings (`wings`).
    if layout.parts.tail > 0 && !matches!(layout.parts.tail_shape, Tail::Fan | Tail::Sickle) {
        super::tail::tail(triangles, layout, layout.parts.tail as f32);
    }
}

/// A spider's round abdomen, or a scorpion's long one, behind the hips: wider and
/// deeper than the front body, as long as it says.
fn abdomen(triangles: &mut Vec<Triangle>, layout: &Layout) {
    let f = |value: i32| value as f32;
    let (across, deep) = layout.spine.chest.half;
    let length = f(layout.parts.abdomen);
    let axes = Axes::of(layout);
    blob(
        triangles,
        axes.at(-length / 2.0) - axes.front * f(deep) * 0.2,
        Vec3::new(f(across) * 1.3, f(deep) * 1.3, length / 2.0),
    );
}

/// The middle of the head, on top of the neck (an insect's in front of its
/// body, `insect::skull`).
pub(super) fn skull(layout: &Layout) -> Vec3 {
    if super::insect::is_insect(layout) {
        return super::insect::skull(layout);
    }
    point(layout.chin()) + Vec3::Y * (layout.head.length / 2) as f32
}

/// The feathers of wings and a fanned or sickle tail, if it has any: drawn apart from the skin,
/// in their own colour.
pub(in crate::item_art) fn wings(layout: &Layout) -> Vec<Triangle> {
    let mut triangles = Vec::new();
    if layout.parts.tail > 0 && layout.parts.tail_shape == Tail::Fan {
        super::fan::build(&mut triangles, layout, layout.parts.tail as f32);
    }
    if layout.parts.tail > 0 && layout.parts.tail_shape == Tail::Sickle {
        super::sickle::build(&mut triangles, layout, layout.parts.tail as f32);
    }
    if layout.parts.wings.folding() {
        folded(&mut triangles, layout);
    }
    if layout.parts.fins {
        super::fins::build(&mut triangles, layout);
    }
    if layout.parts.wings == Wings::Arms {
        for side in Side::BOTH {
            if let Some(arm) = layout.limb(Role::WingArm, side) {
                let path: Vec<Vec3> = layout.joints(arm).into_iter().map(point).collect();
                let reach = arm.bones[0].map_or(0, |bone| bone.span) as f32;
                feathers(&mut triangles, &path, reach, side);
            }
        }
    }
    triangles
}

/// The snout, ears, horns and tusks, placed by the head's middle and half sizes.
pub(super) fn head(triangles: &mut Vec<Triangle>, layout: &Layout, parts: &Parts) {
    let f = |value: i32| value as f32;
    let middle = skull(layout);
    let (across, up, deep) = (
        f(layout.head.half.0),
        f(layout.head.length) / 2.0,
        f(layout.head.half.1),
    );
    let at = |x: f32, y: f32, z: f32| middle + Vec3::new(x, y, z);
    let length = f(parts.snout_length);
    // From where it leaves the face, forwards and a little down, thinning to its end.
    let snout = match parts.snout {
        Snout::Flat => None,
        Snout::Muzzle => Some((
            at(0.0, -up * 0.35, deep * 0.5),
            -up * 0.1,
            across * 0.55,
            across * 0.45,
        )),
        Snout::Long => Some((
            at(0.0, -up * 0.3, deep * 0.4),
            -up * 0.2,
            across * 0.5,
            across * 0.15,
        )),
        Snout::Bill => Some((
            at(0.0, -up * 0.15, deep * 0.7),
            -up * 0.1,
            across * 0.55,
            across * 0.4,
        )),
        Snout::Beak => Some((
            at(0.0, -up * 0.1, deep * 0.7),
            -up * 0.25,
            across * 0.35,
            2.0,
        )),
        Snout::Hooked => {
            hooked(triangles, at(0.0, 0.0, deep * 0.7), length, across);
            None
        }
    };
    if let Some((from, drop, wide, tip)) = snout.filter(|_| length > 0.0) {
        limb(
            triangles,
            &[(from, wide), (from + Vec3::new(0.0, drop, length), tip)],
        );
    }
    for side in Side::BOTH {
        let out = side.sign() as f32;
        if parts.ears > 0 {
            let reach = f(parts.ears);
            let base = at(out * across * 0.9, up * 0.05, -deep * 0.1);
            limb(
                triangles,
                &[
                    (base, 12.0 + reach * 0.15),
                    (
                        base + Vec3::new(out * reach * 0.9, reach * 0.35, -reach * 0.2),
                        4.0,
                    ),
                ],
            );
        }
        let horn = f(parts.horn_length);
        let thick = (horn * 0.12).max(8.0);
        match parts.horns {
            // A beetle's single horn is drawn on its insect's head (`insect.rs`).
            Horns::None | Horns::Beetle => {}
            Horns::Back | Horns::Spiral => {
                let base = at(out * across * 0.5, up * 0.75, deep * 0.1);
                limb(
                    triangles,
                    &[
                        (base, thick),
                        (
                            base + Vec3::new(out * horn * 0.15, horn * 0.4, -horn * 0.5),
                            thick * 0.6,
                        ),
                        (
                            base + Vec3::new(out * horn * 0.25, horn * 0.45, -horn * 0.95),
                            2.0,
                        ),
                    ],
                );
            }
            Horns::Bull | Horns::Upturned | Horns::Forward | Horns::Sweep => {
                let base = at(out * across * 0.85, up * 0.6, 0.0);
                limb(
                    triangles,
                    &[
                        (base, thick),
                        (
                            base + Vec3::new(out * horn * 0.55, horn * 0.05, horn * 0.05),
                            thick * 0.7,
                        ),
                        (
                            base + Vec3::new(out * horn * 0.75, horn * 0.45, horn * 0.1),
                            3.0,
                        ),
                    ],
                );
            }
        }
        if parts.tusks > 0 {
            let tusk = f(parts.tusks);
            let base = at(out * across * 0.35, -up * 0.75, deep * 0.75);
            limb(
                triangles,
                &[
                    (base, 6.0),
                    (base + Vec3::new(out * tusk * 0.1, tusk, tusk * 0.2), 2.0),
                ],
            );
        }
    }
}

/// Feathers along an arm that is a wing, spread out to the side and back from it, a
/// little down, longest at the hand. Both faces are drawn, as the vane is thin.
fn feathers(triangles: &mut Vec<Triangle>, path: &[Vec3], reach: f32, side: Side) {
    let edge: Vec<(Vec3, Vec3)> = (0..=9)
        .map(|step| {
            let t = step as f32 / 9.0 * 3.0;
            let (at, along) = ((t as usize).min(2), t.fract());
            let on_arm = path[at].lerp(path[at + 1], if t >= 3.0 { 1.0 } else { along });
            let long = reach * (0.6 + 0.6 * t / 3.0);
            let tip =
                on_arm + Vec3::new(side.sign() as f32 * long * 0.7, -long * 0.25, -long * 0.55);
            (on_arm, tip)
        })
        .collect();
    for pair in edge.windows(2) {
        let [(a, a_tip), (b, b_tip)] = [pair[0], pair[1]];
        for [p, q, r] in [[a, b, b_tip], [a, b_tip, a_tip]] {
            triangles.push([p, q, r]);
            triangles.push([p, r, q]);
        }
    }
}

/// A hawk's, eagle's, owl's or crow's beak: deep at the face, out level, then
/// hooked down at its tip.
fn hooked(triangles: &mut Vec<Triangle>, from: Vec3, length: f32, across: f32) {
    if length <= 0.0 {
        return;
    }
    limb(
        triangles,
        &[
            (from, across * 0.4),
            (
                from + Vec3::new(0.0, -length * 0.1, length * 0.7),
                across * 0.22,
            ),
            (from + Vec3::new(0.0, -length * 0.45, length), 2.0),
        ],
    );
}

/// A bird's wings folded along its sides, from the shoulders back past the
/// hips; a bat's thin leather ones flatter and longer, a membrane flapped as
/// a bird's are.
fn folded(triangles: &mut Vec<Triangle>, layout: &Layout) {
    let (across, deep, length) = folded_size(layout);
    let leather = layout.parts.wings == Wings::Leather;
    let (thick, tall, long) = match leather {
        true => (0.08, 0.9, 0.7),
        false => (0.25, 0.6, 0.55),
    };
    let axes = Axes::of(layout);
    for side in Side::BOTH {
        let out = Vec3::X * side.sign() as f32 * across * 0.75;
        blob(
            triangles,
            axes.at(length * 0.4) + out,
            Vec3::new(across * thick, deep * tall, length * long),
        );
    }
}

/// Folded wings' sizes: the chest's half width and depth, the length to the shoulders.
fn folded_size(layout: &Layout) -> (f32, f32, f32) {
    let s = &layout.spine;
    (
        s.chest.half.0 as f32,
        s.chest.half.1 as f32,
        s.shoulders as f32,
    )
}

/// Folded wings' bones for flapping (`model::rig`), by side: from a pivot by the
/// shoulder on the wing's inner edge back to its tip, so a turn about the spine
/// lifts the wing away from the body. None without folded (or leather) wings.
pub(in crate::item_art) fn wing_bones(layout: &Layout) -> Vec<(Side, Vec3, Vec3)> {
    if !layout.parts.wings.folding() {
        return Vec::new();
    }
    let (across, _, length) = folded_size(layout);
    let axes = Axes::of(layout);
    (Side::BOTH.into_iter())
        .map(|side| {
            let out = Vec3::X * side.sign() as f32 * across;
            let from = axes.at(length * 0.9) + out * 0.35;
            (side, from, axes.at(-length * 0.1) + out * 0.75)
        })
        .collect()
}
