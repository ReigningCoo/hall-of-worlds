//! Laying a corpse's model down: how far to raise and move it, measured once
//! from its skin, so it lies on the ground over its place (`common::Lying`,
//! which `view3d` draws).

use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use super::corpses::Corpse;
use crate::common::{Fallen, KnockedOut, Lying, TokenModel};
use crate::view3d::{MODEL_SCALE, TOKEN_HALF_THICKNESS};

/// How a model standing with these points (millimetres, up +y, left +x)
/// lies once turned on its right side: its left becomes its top. Raised so
/// its lowest point is on the ground, which is the base's top less the
/// base's thickness `sink`, and moved half its height back so it lies over
/// its place.
pub(super) fn lying_of(points: impl Iterator<Item = [f32; 3]>, sink: f32) -> Option<Lying> {
    let (mut low, mut high, mut tall) = (f32::MAX, f32::MIN, 0.0f32);
    for [x, y, _] in points {
        low = low.min(x);
        high = high.max(x);
        tall = tall.max(y);
    }
    (low <= high).then(|| Lying {
        lift: -low - sink,
        shift: tall / 2.0,
        thick: high - low,
        sink,
        fell: None,
    })
}

/// Bodies whose models are built but not yet laid down: those told of, those
/// just fallen (collapsing from when they died), and companions knocked out
/// (collapsing if seen falling).
type Standing<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static TokenModel,
        Option<&'static Fallen>,
        Option<&'static KnockedOut>,
    ),
    (
        Or<(With<Corpse>, With<Fallen>, With<KnockedOut>)>,
        Without<Lying>,
    ),
>;

/// Lays every body's model down once it is built.
pub(super) fn lay_down(corpses: Standing, meshes: Res<Assets<Mesh>>, mut commands: Commands) {
    // With no base, a model would stand on where the base's top would be.
    let sink = 2.0 * TOKEN_HALF_THICKNESS / MODEL_SCALE;
    for (entity, model, fallen, out) in &corpses {
        let Some(skin) = meshes.get(&model.0.skin) else {
            continue;
        };
        let Some(VertexAttributeValues::Float32x3(points)) =
            skin.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            continue;
        };
        if let Some(lying) = lying_of(points.iter().copied(), sink) {
            let fell = (fallen.map(|fallen| fallen.since)).or(out.and_then(|out| out.fell));
            commands.entity(entity).insert(Lying { fell, ..lying });
        }
    }
}
