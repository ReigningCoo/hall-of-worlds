//! What is on an animal's skin in colours of its own, all in one piece: its eyes, nose
//! and mouth, the insides of its ears, its horns, antlers and tusks, and its hooves.
//! Laid on the skin where it is, so it fits every animal at every age. One mesh, each
//! triangle coloured, so an animal is no more to draw however much it has on it.

use bevy::prelude::*;
use shared::body::Layout;

use super::{HeadAxes, Shaped, Skin, Triangle, crown, person, shank, skin};

mod ears;
mod eyes;
mod face;
mod horny;
mod nose;
mod snout;

pub(super) use ears::outsides as ears;
use face::Face;
pub(super) use face::Kind;

/// Eyes, nostrils and the line of the mouth.
const DARK: [u8; 3] = [24, 18, 16];
/// The spots behind a tiger's ears.
const PALE: [u8; 3] = [236, 232, 222];
const HOOF: [u8; 3] = [62, 53, 46];

/// An animal's details, over a skin of this colour drawn with these triangles; nothing
/// but hooves and claws for a people, none if it is `shod`, or for any other body.
pub(in crate::item_art) fn details(
    layout: &Layout,
    coat: [u8; 3],
    drawn: &[Triangle],
    shod: bool,
) -> Shaped {
    let mut details = Shaped::default();
    let upper = layout.upper_body();
    if skin::is_person(upper.as_ref().unwrap_or(layout)) {
        details.add_hard(person::horny(upper.as_ref().unwrap_or(layout), shod));
        details.paint(HOOF);
    }
    if !skin::is_animal(layout) {
        return details;
    }
    details.add_hard(on_both(shank::hooves(layout)));
    details.paint(HOOF);
    if let Some(shape) = layout.head.shape.filter(|_| layout.head.length > 0) {
        let skin = Skin::whole(layout);
        let face = Face::of(layout, &shape, &skin, drawn);
        eyes::build(&mut details, &face, coat);
        nose::build(&mut details, &face, coat);
        details.add_smooth(ears::insides(layout, &shape));
        details.paint(shade(coat, 0.45));
        if let Some([backs, spots]) = ears::false_eyes(layout, &shape) {
            details.add_smooth(backs);
            details.paint(DARK);
            details.add_smooth(spots);
            details.paint(PALE);
        }
        horny::build(&mut details, layout, &shape);
    }
    details
}

/// What is on the left side, and the same on the right.
fn on_both(mut left: Vec<Triangle>) -> Vec<Triangle> {
    let mirrored = |[a, b, c]: &Triangle| [*a, *c, *b].map(|at| at.with_x(-at.x));
    let right: Vec<Triangle> = left.iter().map(mirrored).collect();
    left.extend(right);
    left
}

/// A triangle turned to face this way.
fn outwards([a, b, c]: Triangle, out: Vec3) -> Triangle {
    match (b - a).cross(c - a).dot(out) >= 0.0 {
        true => [a, b, c],
        false => [a, c, b],
    }
}

/// A colour this much as light, a little warmer the darker it is.
fn shade([r, g, b]: [u8; 3], light: f32) -> [u8; 3] {
    let warm = (1.0 - light) * 26.0;
    [(r, 1.0), (g, 0.55), (b, 0.45)].map(|(c, share)| (f32::from(c) * light + warm * share) as u8)
}

#[cfg(test)]
mod tests;
