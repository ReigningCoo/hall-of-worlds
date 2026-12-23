//! What is on the head of a people that isn't a person's: the same as on an animal's of
//! its sort, laid on its own skin, and a birdfolk's beak.

use bevy::prelude::*;
use shared::body::{Layout, Tail};

use super::super::tail::tail_path;
use super::super::{Shaped, Skin, limb, person, plumage, skin};
use super::face::{Face, Kind};
use super::{beak, ears, eyes, horny, nose, shade};
use crate::item_art::colours::Colours;

pub(super) fn build(details: &mut Shaped, layout: &Layout, colours: &Colours) {
    let Some(shape) = skin::beast_shape(layout) else {
        return;
    };
    let skin = Skin::person(layout);
    let face = Face::of(layout, &shape, &skin, &person::drawn(layout));
    eyes::build(details, &face, colours.skin);
    match face.kind {
        Kind::Bird => beak::build(details, &face, layout.parts.snout_length as f32),
        _ => nose::build(details, &face, colours.skin),
    }
    details.add_smooth(ears::insides(layout, &shape));
    details.paint(shade(colours.skin, 0.45));
    horny::build(details, layout, &shape);
    tuft(details, layout);
    details.paint(shade(colours.skin, 0.4));
    let mut tail = plumage::tail(layout);
    details.triangles.append(&mut tail.triangles);
    details.normals.append(&mut tail.normals);
    let own = |light: u8| {
        colours
            .feathers
            .map(|c| (u16::from(c) * u16::from(light) / 255) as u8)
    };
    details
        .colours
        .extend(tail.colours.iter().map(|[light, ..]| own(*light)));
}

/// The long hair at the end of a bull's tail.
fn tuft(details: &mut Shaped, layout: &Layout) {
    if layout.parts.tail_shape != Tail::Tufted {
        return;
    }
    let long = layout.parts.tail as f32;
    let [.., (on, _), (end, thin)] = tail_path(layout, long);
    let way = (end - on).normalize_or(Vec3::NEG_Z);
    let at = |along: f32| end + (way * along - Vec3::Y * along * along * 0.35) * long;
    let path = [
        (at(-0.12), thin * 0.9),
        (at(-0.03), long * 0.05),
        (at(0.08), long * 0.058),
        (at(0.17), long * 0.034),
        (at(0.26), 2.0),
    ];
    let mut hair = Vec::new();
    limb(&mut hair, &path);
    details.add_smooth(hair);
}
