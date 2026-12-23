//! The neck and head of a body not drawn as an animal's one skin.

use bevy::prelude::*;
use shared::body::Layout;

use super::{Triangle, arachnid, blob, extras, features, head, insect, limb, point, trunk};

/// The neck from the top of the spine, and the head on it with its snout, ears, horns
/// and tusks.
pub(super) fn neck_and_head(triangles: &mut Vec<Triangle>, layout: &Layout) {
    // None at all: a body of jelly (an ooze's, a slime's).
    if layout.head.length <= 0 {
        return;
    }
    // An animal's neck carries on from its trunk; a beast people's is a person's, which
    // neck armour is made to fit.
    match layout.head.shape.is_some() && layout.frame().is_none() {
        true => head::neck(triangles, layout),
        false => neck(triangles, layout),
    }
    head_of(triangles, layout);
}

/// The head alone, with what is on it.
pub(super) fn head_of(triangles: &mut Vec<Triangle>, layout: &Layout) {
    if let Some(shape) = layout.head.shape {
        head::build(triangles, layout, &shape);
        extras::build(triangles, layout);
        return;
    }
    let head = layout.head;
    blob(
        triangles,
        features::skull(layout),
        Vec3::new(
            head.half.0 as f32,
            head.length as f32 / 2.0,
            head.half.1 as f32,
        ),
    );
    features::head(triangles, layout, &layout.parts);
    insect::feelers(triangles, layout);
    insect::horn(triangles, layout);
    arachnid::jaws(triangles, layout);
}

/// A person's neck: round, from a little into the trunk to a little into the head.
fn neck(triangles: &mut Vec<Triangle>, layout: &Layout) {
    let axes = trunk::Axes::of(layout);
    let neck_base = trunk::neck_root(layout);
    let chin = point(layout.chin());
    let up_neck = (chin - neck_base).normalize_or(Vec3::Y);
    let neck = layout.neck.radius as f32;
    limb(
        triangles,
        &[
            (neck_base - axes.along * 20.0, neck),
            (chin + up_neck * 20.0, neck),
        ],
    );
}
