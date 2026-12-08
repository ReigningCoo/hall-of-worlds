//! A body dressed on its frame, in millimetres: what both a character's picture and
//! its model build from.

use bevy::prelude::*;
use shared::body::{Hair, Layout};
use shared::creature::CreatureKind;

use super::super::armour::{set, worn};
use super::super::colours::{self, Colours, material};
use super::super::model::BodyPart;
use super::super::{Look, body, clothing, held, sheath, shield};
/// A body of this kind wearing these, in millimetres on its frame (a person's height,
/// whatever the kind), in its own colours, with what can be seen of its hair; for
/// each piece the body part it moves with whole, if any (`model::BodyPart`: what is
/// held with its hand, a slung shield and what hangs at the hips with the trunk;
/// everything else bends with the body by place); and its layout. The skin and a
/// taur's coat come first, either perhaps empty. `None` for a kind with no frame to
/// wear things on.
pub(in super::super) fn dressed(
    kind: CreatureKind,
    worn: &[Look],
    colours: Colours,
    hair: Hair,
) -> Option<(set::Coloured, Vec<Option<u32>>, Layout)> {
    let layout = Layout::of(kind)?;
    // What is worn is built on the frame and moved into place: on a taur, up onto its
    // lower body.
    let (frame, offset) = layout.worn_frame()?;
    let offset = Vec3::new(offset[0] as f32, offset[1] as f32, offset[2] as f32);
    let (skin, coat) = body::build_coated(&layout);
    let (skin, marked) = body::split_marks(&layout, skin, colours.marks);
    let marks = colours.marks.map_or(colours.skin, |marks| marks.colour);
    let mut pieces: set::Coloured = vec![
        (skin, material(colours.skin)),
        (marked, material(marks)),
        (coat, material(colours.coat)),
        (body::wings(&layout), material(colours.feathers)),
    ];
    // The hair on the upper body's head, for a taur, under whatever covers it.
    let head = layout.upper_body().unwrap_or(layout);
    let cover = super::cover::cover_of(worn, &frame, offset.y);
    pieces.push((body::hair(&head, hair, cover), material(colours.hair)));
    pieces.push((body::coat_hair(&layout), material(colours.mane)));
    pieces.push((body::flesh(&layout), material(colours::FLESH)));
    // An aventail hangs from the helmet worn with it.
    let rim = worn.iter().find_map(|look| match look {
        Look::Head { head, .. } => Some(head.form.rim(&frame)),
        _ => None,
    });
    let wearer = clothing::Wearer::of(&layout, worn);
    for look in worn {
        for (triangles, stuff) in worn::worn(look, &frame, rim.as_deref(), &wearer) {
            let moved = triangles
                .into_iter()
                .map(|triangle| triangle.map(|corner| corner + offset))
                .collect();
            pieces.push((moved, stuff));
        }
    }
    let mut with = vec![None; pieces.len()];
    for (held, hand) in held::held_in_hands(&layout, worn) {
        with.extend(held.iter().map(|_| Some(hand)));
        pieces.extend(held);
    }
    // A taur's upper trunk, where its hips and back are.
    let trunk = match layout.upper {
        Some(_) => BodyPart::UPPER + BodyPart::TRUNK,
        None => BodyPart::TRUNK,
    };
    let on_trunk = [
        shield::slung_on(&layout, worn),
        sheath::hung_on(&layout, worn),
    ];
    for piece in on_trunk.into_iter().flatten() {
        pieces.push(piece);
        with.push(Some(trunk));
    }
    Some((pieces, with, layout))
}
