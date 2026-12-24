//! Laying a corpse's model down: how far to raise and move it, measured once
//! from its skin, so it lies on the ground over its place (`common::Lying`,
//! which `view3d` draws).

use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use super::corpses::Corpse;
use crate::common::{Fallen, KnockedOut, Lying, TokenModel};

/// How a model standing with these points (millimetres, up +y, left +x)
/// lies once turned on its right side: its left becomes its top. Raised so
/// its lowest point is on the ground, and moved half its height back so it
/// lies over its place.
pub(super) fn lying_of(points: impl Iterator<Item = [f32; 3]>) -> Option<Lying> {
    let (mut low, mut high, mut tall) = (f32::MAX, f32::MIN, 0.0f32);
    for [x, y, _] in points {
        low = low.min(x);
        high = high.max(x);
        tall = tall.max(y);
    }
    (low <= high).then(|| Lying {
        lift: -low,
        shift: tall / 2.0,
        thick: high - low,
        flat: false,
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
    for (entity, model, fallen, out) in &corpses {
        let Some(skin) = meshes.get(&model.0.skin) else {
            continue;
        };
        let Some(VertexAttributeValues::Float32x3(points)) =
            skin.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            continue;
        };
        if let Some(lying) = lying_of(points.iter().copied()) {
            let fell = (fallen.map(|fallen| fallen.since)).or(out.and_then(|out| out.fell));
            let lying = match model.0.rig.lies_flat() {
                true => Lying {
                    lift: 0.0,
                    shift: 0.0,
                    thick: lying.shift * 2.0,
                    flat: true,
                    ..lying
                },
                false => lying,
            };
            commands.entity(entity).insert(Lying { fell, ..lying });
        }
    }
}
