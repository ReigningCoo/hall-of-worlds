//! A body dressed on its frame, in millimetres: what both a character's picture and
//! its model build from.

use bevy::prelude::*;
use shared::body::{Hair, Layout};
use shared::creature::CreatureKind;

use super::super::armour::Cover;
use super::super::armour::worn;
use super::super::body::Shaped;
use super::super::colours::{self, Colours, material};
use super::super::hand::Ends;
use super::super::model::{Bends, BodyPart};
use super::super::{Look, body, clothing, held, sheath, shield};

/// A piece and what it is coloured with.
type Coloured = (Shaped, StandardMaterial);

/// How many of the first pieces are the body's own, any perhaps empty: what it
/// wears and holds comes after.
pub(in super::super) const BODY_PIECES: usize = 11;

/// A body of this kind wearing these, in millimetres on its frame (a person's height,
/// whatever the kind), in its own colours, with what can be seen of its hair; for
/// each piece how it bends (`model::Bends`: whole with its hand or the trunk for what
/// is held, a slung shield and what hangs at the hips; what is worn on the body never
/// with the forearms or hands; everything else with the body by place); and its
/// layout. The skin and a
/// taur's coat come first, any perhaps empty. `None` for a kind with no frame to
/// wear things on.
pub(in super::super) fn dressed(
    kind: CreatureKind,
    worn: &[Look],
    colours: Colours,
    hair: Hair,
) -> Option<(Vec<Coloured>, Vec<Bends>, Layout)> {
    let layout = Layout::of_gender(kind, colours.sex)?;
    // What is worn is built on the frame and moved into place: on a taur, up onto its
    // lower body.
    let (frame, offset) = layout.worn_frame()?;
    let offset = Vec3::new(offset[0] as f32, offset[1] as f32, offset[2] as f32);
    // The hair on the upper body's head, for a taur, under whatever covers it.
    let head = layout.upper_body().unwrap_or(layout);
    let cover = super::cover::cover_of(worn, &frame, offset.y);
    let mut ends = Ends::of(worn);
    ends.ears_hidden = body::ears_hidden(&head, hair, &cover);
    // The arms' skin apart: the rest never bends with the forearms or hands, as
    // what is worn over it doesn't, so neither shows through the other.
    let [skin, arms, underwear, coat] = body::build_coated_apart(&layout, colours.top(), ends);
    let (skin, marked) = body::split_marks(&layout, skin, colours.marks);
    let (arms, arms_marked) = body::split_marks(&layout, arms, colours.marks);
    let marks = colours.marks.map_or(colours.skin, |marks| marks.colour);
    // The first six are the skin (`model`'s `SKIN_PIECES`).
    let mut pieces: Vec<Coloured> = vec![
        (body::shaded(&head, skin), material(colours.skin)),
        (marked, material(marks)),
        (
            underwear,
            material(body::underwear::colour_on(colours.skin)),
        ),
        (coat, material(colours.coat)),
        (body::shaded(&head, arms), material(colours.skin)),
        (arms_marked, material(marks)),
        (body::plumage(&layout, &colours), material(colours.feathers)),
    ];
    let mut bends = vec![Bends::Body; 4];
    bends.extend([Bends::Arms; 2]);
    pieces.push((body::hair(&head, hair, cover), material(colours.hair)));
    pieces.push((body::coat_hair(&layout), material(colours.mane)));
    pieces.push((body::flesh(&layout).into(), material(colours::FLESH)));
    // Its face, hooves and claws, and a taur's hooves.
    let details = body::details(&layout, &colours, &[], &ends);
    pieces.push((details, material(colours::PAINTED)));
    debug_assert_eq!(pieces.len(), BODY_PIECES);
    // An aventail hangs from the helmet worn with it.
    let rim = worn.iter().find_map(|look| match look {
        Look::Head { head, .. } => Some(head.form.rim(&frame)),
        _ => None,
    });
    let wearer = clothing::Wearer::of(&layout, worn);
    bends.resize(pieces.len(), Bends::ByPlace);
    for look in worn {
        for (worn, stuff, cover) in worn::worn(look, &frame, rim.as_deref(), &wearer) {
            pieces.push((worn.placed(Quat::IDENTITY, |corner| corner + offset), stuff));
            bends.push(match cover {
                Cover::Body => Bends::Body,
                Cover::Arm => Bends::Arms,
            });
        }
    }
    for (held, hand) in held::held_in_hands(&layout, worn) {
        bends.extend(held.iter().map(|_| Bends::With(hand)));
        pieces.extend(held.into_iter().map(|(held, stuff)| (held.into(), stuff)));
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
    for (piece, stuff) in on_trunk.into_iter().flatten() {
        pieces.push((piece.into(), stuff));
        bends.push(Bends::With(trunk));
    }
    Some((pieces, bends, layout))
}
