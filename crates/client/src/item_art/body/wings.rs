//! Leather wings beside four legs (`shared::body::Wings::Beside`, dragons plan), a pair
//! or two standing from the back over the legs, or those that are the forelegs
//! (`Wings::Walked`), on bodies of any size, each as long as `Parts::wing` says. Each has an arm, a forearm and four long fingers, all bones of
//! their own (`bones.rs`), with a thin skin between them and the body (`membrane.rs`).
//!
//! They are built folded along the back (`fold.rs`; walked on, along the side, `walked.rs`). Every line the skin hangs from (a finger, the
//! body's side) lies nearly along the next when folded, and every point between two
//! lines moves with both by how near it is to each: opening the bones
//! (`animation::flight::beside`) stretches it flat between them.

use shared::body::{Layout, Wings};

use super::{Colours, Shaped, coat_colour, dragons};

mod bones;
mod fold;
mod membrane;
mod walked;

pub(super) use fold::wing_joints;

/// Wings in colours of their own: skin, arms in the hide's, claws.
pub(super) fn build(layout: &Layout, colours: &Colours) -> Shaped {
    let mut wings = Shaped::default();
    let worn = dragons::colours(colours, coat_colour(layout, colours));
    for fold in fold::folds(layout) {
        membrane::build(&mut wings, &fold, worn.wings);
        // An arm that is a leg too is in the skin of the body.
        let arm = layout.parts.wings != Wings::Walked;
        bones::build(&mut wings, &fold, arm, (worn.hide, worn.claws));
    }
    wings
}

/// Colours what was added in greys since `from` as shares of this one.
fn tint(wings: &mut Shaped, from: usize, colour: [u8; 3]) {
    for painted in &mut wings.colours[from..] {
        let light = u16::from(painted[0]);
        *painted = colour.map(|value| (u16::from(value) * light / 255) as u8);
    }
}

#[cfg(test)]
mod tests;
