//! Sprawling reptiles: a crocodile, a giant lizard and a giant tortoise. One smooth skin
//! (`skin/reptile.rs`) for the trunk, neck, head, upper legs and the root of the tail,
//! with the rest of the tail (`tail.rs`) and clawed feet (`leg.rs`) going on from it, and
//! in colours of their own the face (`face.rs`, `eye.rs`), claws, a crocodile's scutes
//! (`scutes.rs`), a tortoise's shell (`shell.rs`), and a dragon's crest, horns and scales
//! (`dragons/`).

use shared::body::Layout;

use super::details::{Face, shade};
use super::{Colours, Shaped, Skin, Triangle, coat_colour, dragons, limb_of, skin};

pub(super) mod eye;
mod face;
mod kinds;
mod leg;
pub(super) mod marks;
pub(super) mod scutes;
mod shell;
mod tail;

pub(super) use face::Head;
pub(super) use kinds::{Kind, head_shape};
pub(super) use leg::{SKIN_TO, is_leg};
pub(super) use shell::room as shell_room;
pub(super) use tail::TailLine;

use kinds::Is;

const CLAW: [u8; 3] = [50, 43, 36];

/// The skin, all in the coat's colour.
pub(super) fn build(layout: &Layout) -> Shaped {
    let skin = Skin::whole(layout);
    let mut body = skin.surface().0;
    tail::build(&mut body, layout, &skin);
    if skin::is_wyrm(layout) {
        // Flat along the belly it lies on, where the neck and the tail swell it.
        for at in body.triangles.iter_mut().flatten() {
            at.y = at.y.max(0.0);
        }
    }
    leg::build(&mut body, layout, &skin);
    // Limbs of the body it is changing from or into.
    let mut others = Vec::new();
    for limb in layout.limbs().filter(|limb| !is_leg(limb)) {
        limb_of(&mut others, layout, limb);
    }
    body.add_hard(others);
    body
}

/// What is in colours of its own on it, over its skin drawn with these triangles.
pub(super) fn details(
    details: &mut Shaped,
    layout: &Layout,
    colours: &Colours,
    drawn: &[Triangle],
) {
    let coat = coat_colour(layout, colours);
    let skin = Skin::whole(layout);
    if let Some(shape) = head_shape(layout) {
        let on = Face::of(layout, &shape, &skin, drawn);
        face::build(details, layout, &on, colours);
    }
    details.add_hard(leg::claws(layout));
    details.paint(colours.dragon.map_or(CLAW, |dragon| dragon.claws));
    if Kind::of(layout).is == Is::Crocodile {
        details.add_hard(scutes::build(layout, &skin));
        details.paint(shade(coat, 0.66));
    }
    if dragons::is_dragon(layout) {
        dragons::details(details, layout, colours, &skin);
    }
    if skin::is_shelled(layout) {
        shell::build(details, layout, colours);
    }
}

/// A shelled body's outside but for its legs and tail, for tack to lie on.
pub(super) fn shell_and_neck(layout: &Layout) -> Vec<Triangle> {
    let (middle, half) = shell::room(layout);
    let (wide, front) = (layout.neck.radius as f32 * 2.0, middle.z + half.z * 0.5);
    let neck = |face: &Triangle| face.iter().all(|at| at.x.abs() < wide && at.z > front);
    let mut faces = shell::faces(layout);
    faces.extend(
        Skin::whole(layout)
            .surface()
            .0
            .triangles
            .into_iter()
            .filter(neck),
    );
    faces
}

#[cfg(test)]
mod tests;
