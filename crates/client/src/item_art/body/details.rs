//! What is on an animal's skin in colours of its own, all in one piece: its eyes, nose
//! and mouth, the insides of its ears, its horns, antlers and tusks, and its hooves.
//! Laid on the skin where it is, so it fits every animal at every age. One mesh, each
//! triangle coloured, so an animal is no more to draw however much it has on it.

use bevy::prelude::*;
use shared::body::Layout;

use super::super::colours::Colours;
use super::super::hand::Ends;

use super::{HeadAxes, Shaped, Skin, Triangle, coat_colour, crown, shank, skin};

mod beak;
mod beast_people;
mod ears;
mod eyes;
mod face;
pub(super) mod horny;
mod nose;
mod person;
mod snout;

pub(super) use ears::outsides as ears;
pub(super) use eyes::{Look, build_as as eyes, spot as eye_spot};
pub(super) use face::{Face, Kind};

/// Eyes, nostrils and the line of the mouth.
const DARK: [u8; 3] = [24, 18, 16];
/// The spots behind a tiger's ears.
const PALE: [u8; 3] = [236, 232, 222];
const HOOF: [u8; 3] = [62, 53, 46];

/// An animal's details, over a skin in these colours drawn with these triangles; a
/// people's face (`details/person.rs`) with its hooves and claws, but what its `ends`
/// hide; a bird's beak and legs (`birds.rs`); nothing for any other body.
pub(in crate::item_art) fn details(
    layout: &Layout,
    colours: &Colours,
    drawn: &[Triangle],
    ends: &Ends,
) -> Shaped {
    let mut details = Shaped::default();
    let coat = coat_colour(layout, colours);
    let upper = layout.upper_body();
    let own = upper.as_ref().unwrap_or(layout);
    if skin::is_person(own) {
        details.add_hard(super::person::horny(own, ends.hide_feet(own)));
        details.paint(HOOF);
        details.add_hard(super::person::feet_hair(own, *ends));
        details.paint(colours.hair);
        person::build(&mut details, own, colours, ends);
        beast_people::build(&mut details, own, colours);
    }
    if skin::is_bird(layout) {
        super::birds::details(&mut details, layout, colours, drawn);
    }
    if skin::is_bat(layout) {
        super::birds::bat::toes(&mut details, layout);
        details_of_head(&mut details, layout, coat, drawn);
    }
    if skin::is_reptile(layout) {
        super::reptiles::details(&mut details, layout, colours, drawn);
    }
    if super::snakes::is_snake(layout) {
        super::snakes::details(&mut details, layout, colours);
    }
    if super::fishes::is_fish(layout) {
        super::fishes::details(&mut details, layout, colours);
    }
    if super::jelly::is_jelly(layout) {
        super::jelly::details(&mut details, layout, colours);
    }
    if super::orb::is_orb(layout) {
        super::orb::details(&mut details, layout, colours);
    }
    if super::arthropods::is_arthropod(layout) {
        super::arthropods::details(&mut details, layout, colours);
    }
    if !skin::is_animal(layout) {
        return details;
    }
    details.add_hard(on_both(shank::hooves(layout)));
    details.paint(HOOF);
    details_of_head(&mut details, layout, coat, drawn);
    details
}

/// What is on a measured head: its eyes, nose, ears' hollows and horns.
fn details_of_head(details: &mut Shaped, layout: &Layout, coat: [u8; 3], drawn: &[Triangle]) {
    let Some(shape) = layout.head.shape.filter(|_| layout.head.length > 0) else {
        return;
    };
    let skin = Skin::whole(layout);
    let face = Face::of(layout, &shape, &skin, drawn);
    eyes::build(details, &face, coat);
    nose::build(details, &face, coat);
    details.add_smooth(ears::insides(layout, &shape));
    details.paint(shade(coat, 0.45));
    if let Some([backs, spots]) = ears::false_eyes(layout, &shape) {
        details.add_smooth(backs);
        details.paint(DARK);
        details.add_smooth(spots);
        details.paint(PALE);
    }
    horny::build(details, layout, &shape);
}

/// What is on the left side, and the same on the right.
pub(super) fn on_both(mut left: Vec<Triangle>) -> Vec<Triangle> {
    let mirrored = |[a, b, c]: &Triangle| [*a, *c, *b].map(|at| at.with_x(-at.x));
    let right: Vec<Triangle> = left.iter().map(mirrored).collect();
    left.extend(right);
    left
}

/// A triangle turned to face this way.
pub(super) fn outwards([a, b, c]: Triangle, out: Vec3) -> Triangle {
    match (b - a).cross(c - a).dot(out) >= 0.0 {
        true => [a, b, c],
        false => [a, c, b],
    }
}

/// A colour this much as light, a little warmer the darker it is.
pub(super) fn shade([r, g, b]: [u8; 3], light: f32) -> [u8; 3] {
    let warm = (1.0 - light) * 26.0;
    [(r, 1.0), (g, 0.55), (b, 0.45)].map(|(c, share)| (f32::from(c) * light + warm * share) as u8)
}

#[cfg(test)]
mod tests;
