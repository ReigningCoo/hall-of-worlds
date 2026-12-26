//! A bird's body: one smooth skin for its body, neck, skull and thighs (`skin/bird.rs`),
//! with its beak and scaly legs in colours of their own laid on it (`beak.rs`, `feet.rs`),
//! and its feathers, wings folded along its sides and a tail (`wing.rs`, `tail.rs`), as
//! thin sheets (`sheet.rs`) in a piece apart. The wings have bones (`folded.rs`) that
//! open them in flight (`animation::flight`).

use shared::body::{Layout, Side, Tail, Wings};

use super::{Shaped, Skin, Triangle, coat_colour};
use crate::item_art::Colours;

pub(super) mod bat;
mod beak;
mod crest;
mod eyes;
mod feet;
mod folded;
pub(super) mod kinds;
mod mask;
mod membrane;
mod ruff;
pub(super) mod sheet;
mod skull;
mod tail;
mod wing;

pub(super) use crest::has_casque;
pub(super) use folded::{WingJoint, wing_joints};
pub(in crate::item_art) use kinds::Kind;
pub(in crate::item_art) use skull::head_shape;
pub(super) use tail::{path as tail_path, root as tail_root};

/// The skin, with tufts on its head if it has any.
pub(super) fn build(layout: &Layout) -> Shaped {
    let mut body = Skin::whole(layout).surface().0;
    if let Some(shape) = head_shape(layout) {
        body.add_smooth(crest::tufts(layout, &shape));
    }
    body
}

/// What is in colours of its own on it, over its skin drawn with these triangles.
pub(super) fn details(
    details: &mut Shaped,
    layout: &Layout,
    colours: &Colours,
    drawn: &[Triangle],
) {
    if let Some(shape) = head_shape(layout).filter(|_| layout.head.length > 0) {
        let skin = Skin::whole(layout);
        let face = super::details::Face::of(layout, &shape, &skin, drawn);
        beak::build(details, layout, &shape, &face);
        crest::casque(details, layout, &shape);
        let coat = coat_colour(layout, colours);
        ruff::build(details, layout);
        if let Some(bare) = Kind::of(layout).mask {
            mask::build(details, &face, bare);
        }
        eyes::build(details, layout, &face, (coat, colours.marks));
    }
    for leg in layout.limbs().filter(|leg| leg.side == Side::Left) {
        feet::build(details, layout, leg);
    }
}

/// The feathers of folded wings, or a bat's skin, and of a fanned or sickle tail, if it has any.
pub(super) fn feathers(layout: &Layout) -> Shaped {
    let mut feathers = Shaped::default();
    match layout.parts.wings {
        Wings::Folded => wing::build(&mut feathers, layout),
        Wings::Leather => membrane::build(&mut feathers, layout),
        Wings::None | Wings::Arms | Wings::Beside(_) | Wings::Walked => {}
    }
    if layout.parts.tail > 0 && matches!(layout.parts.tail_shape, Tail::Fan | Tail::Sickle) {
        tail::build(&mut feathers, layout);
    }
    feathers
}

#[cfg(test)]
mod tests;
