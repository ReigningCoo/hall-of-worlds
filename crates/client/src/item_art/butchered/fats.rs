//! `Fat`: the shape a fat is drawn in, from its key in `parts.ron`: leaf lard
//! in sheets, lard in a block, suet in crumbly lumps, a cake of tallow,
//! poultry fats in a crock, a camel's hump fat and a sheep's fat tail.

use bevy::prelude::*;

use super::super::herb::kit::{Kit, wobble};
use super::shapes::{lump, paint};

/// The shape of a fat.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Fat {
    LeafLard,
    Lard,
    Suet,
    Tallow,
    Goose,
    Duck,
    Schmaltz,
    Hump,
    Tail,
}

/// Each fat's key in `parts.ron`.
const KEYS: [(&str, Fat); 9] = [
    ("leaf_lard", Fat::LeafLard),
    ("lard", Fat::Lard),
    ("suet", Fat::Suet),
    ("tallow", Fat::Tallow),
    ("goose_fat", Fat::Goose),
    ("duck_fat", Fat::Duck),
    ("schmaltz", Fat::Schmaltz),
    ("hump_fat", Fat::Hump),
    ("fat_tail", Fat::Tail),
];

impl Fat {
    /// The fat with this key, or `None` for one not drawn on its own.
    pub fn of_key(key: &str) -> Option<Self> {
        KEYS.iter()
            .find(|(name, _)| *name == key)
            .map(|&(_, fat)| fat)
    }
}

/// Draws a fat.
pub(super) fn draw(kit: &mut Kit, fat: Fat) {
    match fat {
        Fat::LeafLard => leaf_lard(kit),
        Fat::Lard => block(kit, (246, 242, 232)),
        Fat::Suet => suet(kit),
        Fat::Tallow => tallow(kit),
        Fat::Goose => crock(kit, (246, 238, 214)),
        Fat::Duck => crock(kit, (242, 226, 176)),
        Fat::Schmaltz => crock(kit, (236, 200, 120)),
        Fat::Hump => hump(kit),
        Fat::Tail => fat_tail(kit),
    }
}

/// Leaf lard: soft white sheets lying over one another.
fn leaf_lard(kit: &mut Kit) {
    let white = paint(kit, (248, 244, 236), true);
    for n in 0..3 {
        let at = [
            -0.3 + n as f32 * 0.3,
            n as f32 * 0.06,
            -0.12 + n as f32 * 0.12,
        ];
        lump(kit, &white, at, [0.68, 0.07, 0.36], wobble(n, 9, 1) * 0.4);
    }
}

/// A squared block, its corners rounded off.
fn block(kit: &mut Kit, colour: (u8, u8, u8)) {
    let p = paint(kit, colour, false);
    let body = Cuboid::new(1.7, 0.4, 0.8).mesh().build();
    kit.mesh(body, &p, Transform::from_xyz(0.0, 0.2, 0.0));
    for x in [-0.85, 0.85] {
        let end = Vec3::new(x, 0.2, 0.0);
        kit.rod(&p, end - Vec3::Z * 0.4, end + Vec3::Z * 0.4, 0.2);
    }
}

/// Suet: a heap of crumbly white lumps.
fn suet(kit: &mut Kit) {
    let white = paint(kit, (244, 238, 220), false);
    for n in 0..9 {
        let x = wobble(n, 11, 1) * 0.7;
        let z = wobble(n, 11, 2) * 0.3;
        let size = 0.2 + wobble(n, 11, 3).abs() * 0.1;
        let y = 0.1 + (0.7 - x.abs()) * 0.1;
        lump(kit, &white, [x, y, z], [size, size * 0.75, size], x);
    }
}

/// A round cake of tallow, set hard in its bowl's shape.
fn tallow(kit: &mut Kit) {
    let p = paint(kit, (236, 226, 196), false);
    let cake = Cylinder::new(0.85, 0.35).mesh().build();
    let flat = Transform::from_xyz(0.0, 0.17, 0.0).with_scale(Vec3::new(1.1, 1.0, 0.6));
    kit.mesh(cake, &p, flat);
}

/// An earthenware crock, its fat set level at the top.
fn crock(kit: &mut Kit, colour: (u8, u8, u8)) {
    let clay = paint(kit, (166, 96, 56), false);
    let fat = paint(kit, colour, true);
    let pot = Cylinder::new(0.7, 0.45).mesh().build();
    kit.mesh(pot, &clay, Transform::from_xyz(0.0, 0.22, 0.0));
    let rim = Torus::new(0.64, 0.76).mesh().build();
    kit.mesh(rim, &clay, Transform::from_xyz(0.0, 0.45, 0.0));
    let top = Cylinder::new(0.64, 0.02).mesh().build();
    kit.mesh(top, &fat, Transform::from_xyz(0.0, 0.44, 0.0));
}

/// A camel's hump fat: a dome, its skin side down.
fn hump(kit: &mut Kit) {
    let fat = paint(kit, (244, 234, 210), true);
    let skin = paint(kit, (196, 156, 104), false);
    lump(kit, &skin, [0.0, 0.0, 0.0], [0.95, 0.12, 0.48], 0.0);
    lump(kit, &fat, [0.0, 0.1, 0.0], [0.85, 0.45, 0.42], 0.0);
}

/// A sheep's fat tail: a broad lobe, notched at the bottom.
fn fat_tail(kit: &mut Kit) {
    let fat = paint(kit, (244, 236, 216), true);
    lump(kit, &fat, [-0.2, 0.0, 0.0], [0.7, 0.28, 0.48], 0.0);
    for z in [-0.22, 0.22] {
        lump(kit, &fat, [0.55, 0.0, z], [0.4, 0.22, 0.24], 0.0);
    }
}
