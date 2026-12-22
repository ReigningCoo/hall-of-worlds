//! The skin's triangles split by the markings. A faceted skin's are halved along each
//! side first, so the edges are less jagged; an animal's smooth one is cut along them
//! (`smooth.rs`).

use bevy::prelude::*;
use shared::body::Layout;
use shared::sheet::Marks;

use super::super::{Shaped, Triangle};
use super::{Body, smooth};

/// The skin's triangles in the coat's colour, and those in the markings', a smooth
/// skin's still shaded as the one surface, so a marking's edge is no seam.
pub(in crate::item_art) fn split(
    layout: &Layout,
    skin: Shaped,
    marks: Option<Marks>,
) -> (Shaped, Shaped) {
    let Some(marks) = marks else {
        return (skin, Shaped::default());
    };
    let body = Body::of(layout);
    if !skin.normals.is_empty() {
        return smooth::split(&body, &marks, skin);
    }
    let (marked, kept): (Vec<_>, Vec<_>) = (skin.triangles.into_iter())
        .flat_map(halved)
        .partition(|triangle| body.marked(&marks, middle_of(triangle)));
    (kept.into(), marked.into())
}

pub(super) fn middle_of([a, b, c]: &Triangle) -> Vec3 {
    (*a + *b + *c) / 3.0
}

/// A triangle as four, by the middles of its sides.
pub(super) fn halved([a, b, c]: Triangle) -> [Triangle; 4] {
    let (ab, bc, ca) = ((a + b) / 2.0, (b + c) / 2.0, (c + a) / 2.0);
    [[a, ab, ca], [ab, b, bc], [ca, bc, c], [ab, bc, ca]]
}
