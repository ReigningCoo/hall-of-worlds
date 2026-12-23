//! Where on its head a point is, as markings of faces go by.

use bevy::prelude::*;
use shared::body::{HEAD_RINGS, Layout};

use super::super::{HeadAxes, birds, skin, trunk};

/// Where a point is on a measured head, each in shares: from the back of the skull
/// (0) to the nose (1), up from the middle of its ring and across in the ring's half
/// sizes, and whether it is within the head's outline (not on an ear or a horn).
#[derive(Clone, Copy)]
pub(super) struct Place {
    pub(super) along: f32,
    pub(super) up: f32,
    pub(super) across: f32,
    pub(super) inside: bool,
}

pub(super) fn place_on_head(layout: &Layout, at: Vec3) -> Option<Place> {
    let shape = birds::head_shape(layout)?;
    let (along, up, across) = HeadAxes::of(layout, &shape).local(at);
    let ring = match skin::is_bird(layout) {
        // Its beak is no part of its skin.
        true => {
            let brow = shape.rings[skin::skull_rings(&shape) - 1];
            trunk::ring_at(&shape.rings, along.min(brow.along as f32))
        }
        false => trunk::ring_at(&shape.rings, along),
    };
    let deep = ((ring.belly + ring.back) as f32 / 2.0).max(1.0);
    let up = (up - (ring.back - ring.belly) as f32 / 2.0) / deep;
    let across = across / (ring.half as f32).max(1.0);
    // An animal's cheeks and muzzle swell out of its rings, which its ears are behind.
    let swollen = skin::is_animal(layout) && along > 0.0;
    let (round, past) = match skin::is_bird(layout) {
        // Its neck flows into its skull.
        true => (3.0, 0.0),
        false if swollen => (3.5, 0.1),
        false => (1.5, 0.0),
    };
    let (back, nose) = (
        shape.rings[0].along as f32,
        shape.rings[HEAD_RINGS - 1].along as f32,
    );
    let past = 10.0 + (nose - back) * past;
    Some(Place {
        along: (along - back) / (nose - back).max(1.0),
        up,
        across,
        inside: up * up + across * across <= round && along >= back - 10.0 && along <= nose + past,
    })
}
