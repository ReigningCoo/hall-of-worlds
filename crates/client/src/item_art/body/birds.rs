//! A bird's body: one smooth skin for its body, neck, skull and thighs (`skin/bird.rs`),
//! with its beak and scaly legs in colours of their own laid on it (`beak.rs`, `feet.rs`),
//! and its feathers, wings folded along its sides and a tail (`wing.rs`, `tail.rs`), as
//! thin sheets (`sheet.rs`) in a piece apart. The wings have bones (`folded.rs`) that
//! open them in flight (`animation::flight`).

use shared::body::{Layout, Side, Tail, Wings};

use super::{HeadAxes, Shaped, Skin, head};

mod beak;
mod feet;
mod folded;
mod sheet;
mod tail;
mod wing;

pub(in crate::item_art) use folded::wing_joints;
pub(super) use tail::{path as tail_path, root as tail_root};

/// The skin, with tufts on its head if it has any.
pub(super) fn build(layout: &Layout) -> Shaped {
    let mut body = Skin::whole(layout).surface().0;
    if let Some(shape) = layout.head.shape.filter(|_| layout.parts.ears > 0) {
        // An owl's tufts.
        let mut tufts = Vec::new();
        head::ears(&mut tufts, layout, &shape, &HeadAxes::of(layout, &shape));
        body.add_smooth(tufts);
    }
    body
}

/// What is in colours of its own on it.
pub(super) fn details(details: &mut Shaped, layout: &Layout) {
    beak::build(details, layout);
    for leg in layout.limbs().filter(|leg| leg.side == Side::Left) {
        feet::build(details, layout, leg);
    }
}

/// The feathers of folded wings and of a fanned or sickle tail, if it has any.
pub(super) fn feathers(layout: &Layout) -> Shaped {
    let mut feathers = Shaped::default();
    if layout.parts.wings == Wings::Folded {
        wing::build(&mut feathers, layout);
    }
    if layout.parts.tail > 0 && matches!(layout.parts.tail_shape, Tail::Fan | Tail::Sickle) {
        tail::build(&mut feathers, layout);
    }
    feathers
}

#[cfg(test)]
mod tests;
