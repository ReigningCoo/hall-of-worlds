//! One worn thing built in place on a frame, coloured as its own picture is: what a
//! character's picture is made of.

use shared::body::Frame;
use shared::item::Quality;

use super::set::Covered;
use super::{
    Cover, Made, Model, arms, feet, hands, head, legs, neck, set, shoulders, torso, waist,
};
use crate::item_art::{Look, clothing, footwear, necklace, under};

/// A worn thing's parts on this frame, for the looks that are worn on a body; none
/// for others. An aventail hangs from `rim`, the helmet worn with it, if any; clothes
/// are cut for `wearer`. Each part says what it covers (`Cover`), for how it bends.
pub(in crate::item_art) fn worn(
    look: &Look,
    frame: &Frame,
    rim: Option<&[[i32; 3]]>,
    wearer: &clothing::Wearer,
) -> Covered {
    match look {
        Look::Hands { hands: l, quality } => dressed(
            hands::build_pair(&l.form, frame, l.digits, wearer.grips),
            &l.form,
            *quality,
        ),
        Look::Shoulders {
            shoulders: l,
            quality,
        } => dressed(shoulders::build_pair(&l.form, frame), &l.form, *quality),
        Look::Torso { torso: l, quality } => {
            dressed(torso::build(&l.form, frame), &l.form, *quality)
        }
        Look::Head { head: l, quality } => dressed(head::build(&l.form, frame), &l.form, *quality),
        Look::Arms { arms: l, quality } => dressed(arms::build(&l.form, frame), &l.form, *quality),
        Look::Legs { legs: l, quality } => dressed(legs::build(&l.form, frame), &l.form, *quality),
        Look::Waist { waist: l, quality } => {
            dressed(waist::build(&l.form, frame), &l.form, *quality)
        }
        Look::Feet { feet: l, quality } => dressed(feet::build(&l.form, frame), &l.form, *quality),
        Look::Neck { neck: l, quality } => {
            let model = match rim {
                Some(rim) => neck::build_under(&l.form, frame, rim),
                None => neck::build(&l.form, frame),
            };
            dressed(model, &l.form, *quality)
        }
        Look::Footwear {
            footwear: l,
            quality,
        } => dressed(footwear::build(&l.form, frame), &l.form, *quality),
        Look::Under { under: l, quality } => dressed(
            under::build(&l.form, frame, under_fit(wearer)),
            &l.form,
            *quality,
        ),
        Look::Clothing {
            clothing: l,
            quality,
        } => dressed(
            clothing::build_for(&l.form, frame, clothing::Fit::Worn(*wearer), l.digits),
            &l.form,
            *quality,
        ),
        Look::Necklace {
            necklace: l,
            quality,
        } => (necklace::worn(l, frame, *quality).into_iter())
            .map(|(triangles, material)| (triangles.into(), material, Cover::Body))
            .collect(),
        Look::Set { set: l, quality } => {
            set::build(&l.form, frame, (l.digits, wearer.grips), *quality)
        }
        _ => Covered::new(),
    }
}

/// How close underclothes keep: closest when there is anything over them.
fn under_fit(wearer: &clothing::Wearer) -> under::Fit {
    match wearer.chest_out.is_some() || wearer.covered.torso {
        true => under::Fit::Tucked,
        false => under::Fit::Shown,
    }
}

/// A piece's parts, soft ones shaded smooth, in their colours.
pub(super) fn dressed(model: Model, form: &impl Made, quality: Option<Quality>) -> Covered {
    (model.shaded(|stuff| form.soft(stuff)).into_iter())
        .map(|(stuff, shaped, cover)| (shaped, form.material(stuff, quality), cover))
        .collect()
}

#[cfg(test)]
mod tests;
