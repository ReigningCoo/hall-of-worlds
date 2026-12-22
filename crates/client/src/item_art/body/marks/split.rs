//! The skin's triangles split by the markings. They are halved along each side first, so
//! the edges are less jagged: all of a faceted skin's, but only those a marking's edge
//! runs through of an animal's finer smooth one.

use bevy::prelude::*;
use shared::body::Layout;
use shared::sheet::Marks;

use super::super::{Shaped, Triangle};
use super::Body;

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
        return split_smooth(&body, &marks, skin);
    }
    let (marked, kept): (Vec<_>, Vec<_>) = (skin.triangles.into_iter())
        .flat_map(halved)
        .partition(|triangle| body.marked(&marks, middle_of(triangle)));
    (kept.into(), marked.into())
}

/// A smooth skin's triangles in the coat's colour and in the markings', halving only
/// those with some of each.
fn split_smooth(body: &Body, marks: &Marks, skin: Shaped) -> (Shaped, Shaped) {
    let (mut kept, mut marked) = (Shaped::default(), Shaped::default());
    let mut add = |triangle: Triangle, normals: Triangle, is_marked: bool| {
        let on = if is_marked { &mut marked } else { &mut kept };
        on.triangles.push(triangle);
        on.normals.push(normals);
    };
    for (triangle, normals) in skin.triangles.into_iter().zip(skin.normals) {
        let is_marked = body.marked(marks, middle_of(&triangle));
        if triangle
            .iter()
            .all(|at| body.marked(marks, *at) == is_marked)
        {
            add(triangle, normals, is_marked);
            continue;
        }
        for (part, normals) in halved(triangle).into_iter().zip(halved(normals)) {
            let normals = normals.map(Vec3::normalize_or_zero);
            add(part, normals, body.marked(marks, middle_of(&part)));
        }
    }
    (kept, marked)
}

fn middle_of([a, b, c]: &Triangle) -> Vec3 {
    (*a + *b + *c) / 3.0
}

/// A triangle as four, by the middles of its sides.
fn halved([a, b, c]: Triangle) -> [Triangle; 4] {
    let (ab, bc, ca) = ((a + b) / 2.0, (b + c) / 2.0, (c + a) / 2.0);
    [[a, ab, ca], [ab, b, bc], [ca, bc, c], [ab, bc, ca]]
}
