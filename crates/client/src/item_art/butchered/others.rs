//! `Other`: the shape any other part is drawn in, from its key in
//! `parts.ron`: crossed bones, a curved horn, antlers, a pair of hooves,
//! tusks, fangs and a bundle of sinew here; feathers, down, hair and fleece
//! in the animal's coat in `coats.rs`.

use bevy::prelude::*;

use super::super::herb::kit::{Kit, wobble};
use super::joints::bone;
use super::shapes::{arc, curve, lump, paint};
use super::{Paints, coats};

/// The shape of another part.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Other {
    Bones,
    Horn,
    Antlers,
    Hooves,
    Tusks,
    Fangs,
    Sinew,
    Feathers,
    Down,
    Hair,
    Fleece,
}

/// Each part's key in `parts.ron`.
const KEYS: [(&str, Other); 11] = [
    ("bones", Other::Bones),
    ("horn", Other::Horn),
    ("antlers", Other::Antlers),
    ("hooves", Other::Hooves),
    ("tusks", Other::Tusks),
    ("fangs", Other::Fangs),
    ("sinew", Other::Sinew),
    ("feathers", Other::Feathers),
    ("down", Other::Down),
    ("hair", Other::Hair),
    ("fleece", Other::Fleece),
];

impl Other {
    /// The part with this key, or `None` for one not drawn on its own.
    pub fn of_key(key: &str) -> Option<Self> {
        KEYS.iter()
            .find(|(name, _)| *name == key)
            .map(|&(_, other)| other)
    }
}

/// Draws another part.
pub(super) fn draw(kit: &mut Kit, paints: &Paints, other: Other) {
    match other {
        Other::Bones => bones(kit, paints),
        Other::Horn => horn(kit),
        Other::Antlers => antlers(kit),
        Other::Hooves => hooves(kit, paints),
        Other::Tusks => tusks(kit),
        Other::Fangs => fangs(kit),
        Other::Sinew => sinew(kit),
        Other::Feathers => coats::feathers(kit, paints),
        Other::Down => coats::down(kit, paints),
        Other::Hair => coats::hair(kit, paints),
        Other::Fleece => coats::fleece(kit, paints),
    }
}

/// Two long bones crossed, a knob at each end.
fn bones(kit: &mut Kit, paints: &Paints) {
    for z in [-0.35, 0.35] {
        let from = Vec3::new(-0.85, 0.0, z);
        let to = Vec3::new(0.85, 0.06, -z);
        bone(kit, paints, from, to, 0.08);
        kit.blob(&paints.bone, from, Vec3::splat(0.14), (0.0, 0.0));
    }
}

/// A horn curving from its wide open base to its point.
fn horn(kit: &mut Kit) {
    let horn = paint(kit, (190, 170, 130), true);
    let tip = paint(kit, (70, 60, 50), true);
    let points = arc(Vec3::new(0.0, 0.0, 0.9), 1.1, 3.6, 5.9, 8);
    curve(kit, &horn, &points, 0.3, 0.07);
    let end = points[points.len() - 1];
    kit.blob(&tip, end, Vec3::splat(0.08), (0.0, 0.0));
}

/// Antlers: a main beam with tines branching off it, bone brown.
fn antlers(kit: &mut Kit) {
    let antler = paint(kit, (170, 140, 104), false);
    let beam = [
        Vec3::new(-0.95, 0.0, 0.3),
        Vec3::new(-0.4, 0.0, 0.15),
        Vec3::new(0.2, 0.0, 0.0),
        Vec3::new(0.95, 0.0, -0.25),
    ];
    curve(kit, &antler, &beam, 0.1, 0.06);
    let tines = [
        (-0.6, 0.2, -0.45, -0.35),
        (-0.05, 0.05, 0.1, -0.45),
        (0.5, -0.1, 0.65, 0.35),
    ];
    for (x, z, tx, tz) in tines {
        let from = Vec3::new(x, 0.0, z);
        let to = Vec3::new(tx, 0.0, tz);
        kit.cone(&antler, from, to, 0.07);
    }
    kit.blob(&antler, beam[0], Vec3::splat(0.15), (0.0, 0.0));
}

/// A pair of cloven hooves, their soles down and toes forward.
fn hooves(kit: &mut Kit, paints: &Paints) {
    for x in [-0.5, 0.5] {
        for z in [-0.17, 0.17] {
            lump(kit, &paints.hoof, [x, 0.0, z], [0.38, 0.26, 0.16], z * -1.2);
        }
        lump(
            kit,
            &paints.skin,
            [x - 0.3, 0.12, 0.0],
            [0.14, 0.12, 0.3],
            0.0,
        );
    }
}

/// A pair of curved tusks, ivory, lying side by side.
fn tusks(kit: &mut Kit) {
    let ivory = paint(kit, (240, 230, 200), true);
    for (x, z) in [(-0.1, 0.45), (0.1, 0.85)] {
        let points = arc(Vec3::new(x, 0.0, z), 0.9, 3.5, 5.9, 8);
        curve(kit, &ivory, &points, 0.13, 0.04);
    }
}

/// Fangs in a row, each a curved point with its root.
fn fangs(kit: &mut Kit) {
    let tooth = paint(kit, (240, 234, 214), true);
    for n in 0..4 {
        let x = -0.75 + n as f32 * 0.5;
        let base = Vec3::new(x, 0.0, 0.25);
        let tip = base + Vec3::new(0.1 + wobble(n, 13, 1) * 0.05, 0.0, -0.6);
        kit.cone(&tooth, base, tip, 0.13);
        lump(kit, &tooth, [x, 0.0, 0.32], [0.11, 0.1, 0.12], 0.0);
    }
}

/// A bundle of dried sinew, pale strands tied in the middle.
fn sinew(kit: &mut Kit) {
    let strand = paint(kit, (226, 206, 168), false);
    let tie = paint(kit, (150, 120, 84), false);
    for n in 0..7 {
        let z = -0.24 + n as f32 * 0.08;
        let spread = wobble(n, 15, 1) * 0.12;
        let from = Vec3::new(-0.95, 0.0, z * 1.4 + spread);
        let to = Vec3::new(0.95, 0.0, z * 1.4 - spread);
        curve(
            kit,
            &strand,
            &[from, Vec3::new(0.0, 0.02, z * 0.6), to],
            0.04,
            0.03,
        );
    }
    let middle = Vec3::new(0.0, 0.02, 0.0);
    kit.rod(&tie, middle - Vec3::Z * 0.22, middle + Vec3::Z * 0.22, 0.07);
}
