//! The head of a people that isn't a person's (a kobold's, a lizardfolk's, a minotaur's,
//! a birdfolk's) in their one skin: the neck widening into the back of the skull, and
//! the head through its rings, kept where helmets leave it room (`outline.rs`).

use bevy::prelude::*;
use shared::body::{HEAD_RINGS, HeadShape, Layout, People, Ring, Snout};

use super::super::head::{HeadAxes, crown};
use super::super::{person, point, trunk};
use super::blend::{Blend, Solid};
use super::ringed::Ringed;
use super::solid::{Section, Tube};
use super::{face, is_person};

/// How many more cubes a skin with a head in it is made of, as a share of one without.
const MORE: f32 = 0.42;
/// How high a lizard's crown is, as a share of a person's.
const FLAT: f32 = 0.74;
/// How high its nape is beside its crown, and how far back that is, as a share of the way
/// to the back of the head.
const NAPE: f32 = 0.62;
const CROWN_AT: f32 = 0.4;
/// The ring at the end of the brow's slope.
const NOSE: usize = 6;

/// A bird's skull from its nape to where its beak grows, inside the oval a person's head
/// fills: how far along, its half width, and how far up its top and down its underside
/// are from the middle, all in the oval's half sizes.
const BIRD: [[f32; 4]; HEAD_RINGS] = [
    [-1.0, 0.0, 0.05, 0.05],
    [-0.86, 0.5, 0.5, 0.55],
    [-0.55, 0.82, 0.83, 0.86],
    [-0.15, 0.98, 0.98, 0.98],
    [0.25, 0.92, 0.95, 0.93],
    [0.58, 0.72, 0.72, 0.74],
    [0.8, 0.5, 0.42, 0.52],
    [0.93, 0.32, 0.18, 0.32],
];

/// The outline of a people's head, `None` for a person's (`person::head::shape`).
pub(in crate::item_art::body) fn beast_shape(layout: &Layout) -> Option<HeadShape> {
    if !is_person(layout) || person::head::shape(layout).is_some() {
        return None;
    }
    let plain = || match layout.parts.snout {
        Snout::Beak | Snout::Hooked => bird(layout),
        _ => HeadShape::plain(&layout.head, &layout.parts),
    };
    let shape = layout.head.shape.unwrap_or_else(plain);
    Some(match layout.parts.people {
        People::Kobold | People::Lizardfolk => flat(shape),
        People::Minotaur => sloping(shape),
        _ => shape,
    })
}

/// A bull's: its brow in one slope from the crown down to the nose.
fn sloping(mut shape: HeadShape) -> HeadShape {
    let (highest, nose) = (crown(&shape), shape.rings[NOSE]);
    for ring in &mut shape.rings[..NOSE] {
        let on = (ring.along - highest.along) as f32 / (nose.along - highest.along).max(1) as f32;
        let line = highest.back as f32 + (nose.back - highest.back) as f32 * on.max(0.0);
        ring.back = ring.back.min(line as i32);
    }
    shape
}

/// A lizard's: low, highest well back, sloping one way to the brow and the other into
/// the nape.
fn flat(mut shape: HeadShape) -> HeadShape {
    let highest = crown(&shape);
    let [nape, .., nose] = shape.rings;
    // Where the snout begins, under the brow.
    let brow = (shape.rings.into_iter())
        .find(|ring| ring.along > highest.along)
        .unwrap_or(nose);
    let top = highest.back as f32 * FLAT;
    let at = nape.along as f32 * CROWN_AT;
    for ring in &mut shape.rings {
        let along = ring.along as f32;
        if along >= brow.along as f32 {
            break;
        }
        let to = match along > at {
            true => brow.back as f32 / top,
            false => NAPE,
        };
        let end = if along > at { brow.along } else { nape.along } as f32;
        let on = (along - at) / (end - at);
        let tall = (ring.back + ring.belly) as f32;
        ring.back = (top * (1.0 + (to - 1.0) * on * on)) as i32;
        // Never inside out where it closes behind.
        ring.belly = ring.belly.max((tall * FLAT) as i32 - ring.back);
    }
    shape
}

fn bird(layout: &Layout) -> HeadShape {
    let (across, deep) = layout.head.half;
    let up = layout.head.length as f32 / 2.0;
    let rings = BIRD.map(|[along, half, top, under]| Ring {
        along: (deep as f32 * along) as i32,
        half: (across as f32 * half) as i32,
        belly: (up * (under - 1.0)) as i32,
        back: (up * (1.0 + top)) as i32,
    });
    HeadShape { pitch: 0, rings }
}

/// The neck, `full` as thick as collars fit it at its root, and the head.
pub(super) fn neck_and_head(blend: &mut Blend, layout: &Layout, shape: &HeadShape, full: f32) {
    let (root, chin) = (trunk::neck_root(layout), point(layout.chin()));
    let up = (chin - root).normalize_or(Vec3::Y);
    let thick = layout.neck.radius as f32 * full;
    let axes = HeadAxes::of(layout, shape);
    let skull = crown(shape);
    let half = skull.half as f32;
    let at = |along: Vec3, share: f32| Section::new(along, thick * share, thick * share);
    let into = axes.at(skull.along as f32 * 0.8, skull.back as f32 * 0.42, 0.0);
    let sections = [
        at(root - up * thick * 0.4, 0.98),
        at(root.lerp(chin, 0.4), 0.95),
        at(chin.lerp(into, 0.12), 1.12),
        Section::new(into, half * 0.8, half * 0.8),
    ];
    let last = sections.len() - 2;
    let tubes = (sections.windows(2).enumerate()).map(|(at, pair)| {
        let tube = Tube::new(pair[0], pair[1]);
        if at == last { tube.blunt() } else { tube }
    });
    blend.add(Solid::Chain(tubes.collect()), thick * 0.7);
    let origin = axes.at(0.0, 0.0, 0.0);
    let way = |along: f32, up: f32| axes.at(along, up, 0.0) - origin;
    let head = Ringed::new(origin, way(1.0, 0.0), way(0.0, -1.0), &shape.rings);
    blend.add_fine(Solid::Ringed(head), thick * 0.5);
    face::build(blend, layout, shape);
    blend.more = MORE;
}
