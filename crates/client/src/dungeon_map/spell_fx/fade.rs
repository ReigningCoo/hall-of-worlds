//! Each drawn piece of a spell lasts a moment: growing, shrinking or fading
//! as it goes, then gone.

use bevy::prelude::*;

use super::super::CELL_SIZE;
use super::breath::Blown;
use crate::common::{DrawOrigin, DrawnGround};

/// A piece of a spell drawn for a while.
#[derive(Component)]
pub(crate) struct Fx {
    /// When it was drawn and how long it lasts, in `Time`'s seconds.
    pub(super) born: f64,
    pub(super) life: f32,
    /// Its full size (the transform's scale).
    pub(super) size: Vec3,
    pub(super) grow: Grow,
    /// How its own material fades; `None` for a shared one, which shrinks
    /// instead.
    pub(super) fades: Option<Fades>,
}

/// How a material of a piece's own fades to nothing, from its full colour.
#[derive(Clone, Copy)]
pub(super) enum Fades {
    /// A glow, dimming from the first.
    Glow(LinearRgba),
    /// A cloud, thinning only towards the end: what it warns of (fire, gas)
    /// lasts as long as it does.
    Mist(LinearRgba),
    /// Breath, going from its colour at the mouth to its colour at its
    /// furthest and thinning towards the end; a mist by its alpha, or a glow.
    Breath {
        near: LinearRgba,
        far: LinearRgba,
        mist: bool,
    },
}

impl Fades {
    /// Its colour at `age`, from 0 to 1.
    fn at(self, age: f32) -> LinearRgba {
        match self {
            Self::Glow(colour) => colour * ((1.0 - age) * (1.0 - age)),
            Self::Mist(colour) => colour.with_alpha(colour.alpha * (1.0 - age.powi(4))),
            Self::Breath { near, far, mist } => {
                let (colour, left) = (near.mix(&far, age), 1.0 - age.powi(3));
                match mist {
                    true => colour.with_alpha(colour.alpha * left),
                    false => (colour * left).with_alpha(1.0),
                }
            }
        }
    }
}

/// How its size changes over its life.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Grow {
    /// The same all along.
    Steady,
    /// Quickly from a fifth to full in its first third.
    Spread,
    /// Steadily from a seventh to full.
    Swell,
    /// From full to nothing.
    Shrink,
}

/// Sizes, fades and at the end takes away every piece.
pub(crate) fn fade_fx(
    mut commands: Commands,
    time: Res<Time>,
    mut pieces: Query<(
        Entity,
        &Fx,
        &mut Transform,
        &MeshMaterial3d<StandardMaterial>,
    )>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let now = time.elapsed_secs_f64();
    for (entity, fx, mut transform, material) in &mut pieces {
        let age = ((now - fx.born) as f32 / fx.life.max(0.01)).max(0.0);
        if age >= 1.0 {
            commands.entity(entity).try_despawn();
            continue;
        }
        let scale = match fx.grow {
            Grow::Steady => 1.0,
            Grow::Spread => 0.2 + 0.8 * (age * 3.0).min(1.0),
            Grow::Swell => 0.15 + 0.85 * age,
            Grow::Shrink => 1.0 - age,
        };
        transform.scale = fx.size * scale;
        if let Some(fades) = fx.fades
            && let Some(mut material) = materials.get_mut(&material.0)
        {
            material.base_color = Color::LinearRgba(fades.at(age));
        }
    }
}

/// Keeps every piece over its own ground when the place drawing is measured
/// from moves (in the wilderness, as the player walks on): before any new
/// ones are drawn from there.
pub(crate) fn follow_origin(
    ground: Res<DrawnGround>,
    mut last: Local<Option<DrawOrigin>>,
    mut pieces: Query<(&mut Transform, Option<&mut Blown>), With<Fx>>,
) {
    let now = ground.origin;
    let Some(was) = last.replace(now).filter(|&was| was != now) else {
        return;
    };
    let moved = now.cell(was.x, was.y) * CELL_SIZE;
    let moved = Vec3::new(moved.x, 0.0, moved.y);
    for (mut transform, blown) in &mut pieces {
        transform.translation += moved;
        if let Some(mut blown) = blown {
            blown.from += moved;
            blown.to += moved;
        }
    }
}

#[cfg(test)]
mod tests;
