//! Puffs of breath blown from a mouth, slowing as they reach their place.

use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use super::super::fade::{Fades, Fx, Grow};
use super::super::kit::{glow_material, mist_material};
use super::super::paint::Paint;
use super::Looks;
use super::sprite::{Pictures, Sprite3d};
use crate::dungeon_map::parts::ScenePiece;

/// Drawn after puddles and other see-through ground, whose middles may be
/// nearer: how much nearer it is sorted as being, in world units.
const OVER_GROUND: f32 = 20.0;

/// A puff on its way: where from and to.
#[derive(Component)]
pub(crate) struct Blown {
    pub(in crate::dungeon_map::spell_fx) from: Vec3,
    pub(in crate::dungeon_map::spell_fx) to: Vec3,
}

/// A puff to draw: where from and to, and how big it grows.
pub(super) struct Puff {
    pub from: Vec3,
    pub to: Vec3,
    pub size: f32,
}

/// How far along it is at `age` (0 to 1): fast from the mouth.
fn along(age: f32) -> f32 {
    1.0 - (1.0 - age.clamp(0.0, 1.0)).powi(2)
}

/// Draws `puffs`, blown `ago` seconds since and lasting `life` in all: each
/// swelling as it goes, or, if it goes nowhere, standing at its full size.
pub(super) fn blow(
    paint: &mut Paint,
    pictures: &Pictures,
    puffs: Vec<Puff>,
    looks: &Looks,
    (ago, life): (f32, f32),
) {
    let mut material = match looks.mist {
        true => mist_material(looks.near),
        false => glow_material(looks.near),
    };
    material.base_color_texture = Some(pictures.billow.clone());
    material.depth_bias = OVER_GROUND;
    let material = paint.add_material(material);
    let born = paint.now() - f64::from(ago);
    for Puff { from, to, size } in puffs {
        let fx = Fx {
            born,
            life,
            size: Vec3::splat(size),
            grow: if from == to {
                Grow::Steady
            } else {
                Grow::Swell
            },
            fades: Some(Fades::Breath {
                near: looks.near,
                far: looks.far,
                mist: looks.mist,
            }),
        };
        let turn = paint.random() * std::f32::consts::TAU;
        paint.commands.spawn((
            Mesh3d(pictures.square.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(from).with_scale(Vec3::splat(size * 0.15)),
            fx,
            Blown { from, to },
            Sprite3d {
                at: from,
                turn,
                nearer: 0.7,
            },
            NotShadowCaster,
            ScenePiece,
        ));
    }
}

/// Moves every puff on.
pub(crate) fn blow_puffs(time: Res<Time>, mut puffs: Query<(&Blown, &Fx, &mut Sprite3d)>) {
    let now = time.elapsed_secs_f64();
    for (blown, fx, mut sprite) in &mut puffs {
        let age = (now - fx.born) as f32 / fx.life.max(0.01);
        sprite.at = blown.from.lerp(blown.to, along(age));
    }
}
