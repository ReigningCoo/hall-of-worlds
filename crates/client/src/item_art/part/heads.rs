//! Weapon heads, arrowheads and bolt heads, and a crossbow's prod, in
//! millimetres: x across, y up, z out of the picture. Heads stand on their
//! sockets, as they go onto a haft.

use bevy::prelude::*;
use shared::part::HeadOf;
use shared::ranged::Head;

use crate::item_art::ranged::ammo::add_head;
use crate::item_art::ranged::model::{Model, Stuff};

const METAL: Stuff = Stuff::Main;

fn at(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

/// A socket or eye for the haft, upright from `bottom` to `top`.
fn socket(model: &mut Model, bottom: f32, top: f32, radius: f32) {
    model.rod(
        METAL,
        &[(at(0.0, bottom), radius), (at(0.0, top), radius * 0.85)],
    );
}

/// A weapon's head, by the weapon it becomes.
pub(super) fn weapon_head(model: &mut Model, head: HeadOf) {
    match head {
        HeadOf::Axe => {
            // A bearded blade off the eye, a short poll behind.
            socket(model, -40.0, 40.0, 16.0);
            let blade = [
                at(12.0, -18.0),
                at(95.0, -70.0),
                at(120.0, -30.0),
                at(125.0, 35.0),
                at(110.0, 60.0),
                at(12.0, 24.0),
            ];
            model.plate(METAL, &blade, 5.0);
            model.block(
                METAL,
                Vec3::new(-24.0, 0.0, 0.0),
                Vec3::new(10.0, 20.0, 12.0),
            );
        }
        HeadOf::Spear => {
            socket(model, -90.0, 30.0, 11.0);
            let leaf = [
                at(0.0, 230.0),
                at(30.0, 120.0),
                at(24.0, 55.0),
                at(0.0, 25.0),
                at(-24.0, 55.0),
                at(-30.0, 120.0),
            ];
            model.plate(METAL, &leaf, 4.0);
        }
        HeadOf::Polearm => {
            // A glaive's broad, curved blade with a hook on its back.
            socket(model, -150.0, -20.0, 13.0);
            let blade = [
                at(-14.0, -30.0),
                at(30.0, -30.0),
                at(50.0, 150.0),
                at(20.0, 320.0),
                at(-12.0, 250.0),
                at(-35.0, 120.0),
                at(-14.0, 110.0),
            ];
            model.plate(METAL, &blade, 4.0);
        }
        HeadOf::Mace => {
            // A flanged head on its socket, a spike on top.
            socket(model, -70.0, 30.0, 14.0);
            model.ball(
                METAL,
                Vec3::new(0.0, 45.0, 0.0),
                Vec3::new(30.0, 45.0, 30.0),
            );
            for side in [-1.0, 1.0] {
                let flange = [
                    at(side * 10.0, 0.0),
                    at(side * 62.0, 30.0),
                    at(side * 62.0, 62.0),
                    at(side * 10.0, 92.0),
                ];
                model.plate(METAL, &flange, 4.0);
            }
            model.cone(
                METAL,
                Vec3::new(0.0, 85.0, 0.0),
                Vec3::new(0.0, 125.0, 0.0),
                10.0,
            );
        }
        HeadOf::Hammer => {
            // A block across the eye, its face one side and a peen the other.
            socket(model, -50.0, 60.0, 14.0);
            model.block(
                METAL,
                Vec3::new(20.0, 30.0, 0.0),
                Vec3::new(55.0, 22.0, 22.0),
            );
            model.cone(
                METAL,
                Vec3::new(-30.0, 30.0, 0.0),
                Vec3::new(-85.0, 20.0, 0.0),
                16.0,
            );
        }
    }
}

/// Three arrowheads (or squatter bolt heads) side by side.
pub(super) fn arrowheads(model: &mut Model, head: Head, bolt: bool) {
    let (length, radius) = if bolt { (45.0, 6.5) } else { (55.0, 4.5) };
    let apart = if matches!(head, Head::Broadhead | Head::Barbed) {
        50.0
    } else {
        36.0
    };
    for (n, x) in [-apart, 0.0, apart].into_iter().enumerate() {
        let mut one = Model::default();
        add_head(&mut one, head, -length / 2.0, length / 2.0, radius);
        let lift = if n == 1 { 6.0 } else { 0.0 };
        moved(model, one, Vec3::new(x, lift, 0.0));
    }
}

/// A crossbow's steel prod: a flat bar bowed towards its middle.
pub(super) fn prod(model: &mut Model) {
    let path: Vec<(Vec2, f32, f32)> = (-6..=6)
        .map(|step| {
            let x = step as f32 * 50.0;
            let bow = (x / 300.0) * (x / 300.0);
            // Thinner towards its tips.
            let thick = 9.0 - bow * 4.0;
            (at(x, -bow * 60.0), thick, 16.0)
        })
        .collect();
    model.slab(METAL, &path);
}

/// `from`'s triangles added to `into`, moved by `by`.
fn moved(into: &mut Model, from: Model, by: Vec3) {
    for (into, from) in into.triangles.iter_mut().zip(from.triangles) {
        into.extend(
            from.into_iter()
                .map(|triangle| triangle.map(|corner| corner + by)),
        );
    }
}
