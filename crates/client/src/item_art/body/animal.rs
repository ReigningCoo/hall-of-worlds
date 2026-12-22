//! A four-legged animal's body, and a taur's lower one: one smooth skin for its trunk,
//! neck, head and upper legs (`skin.rs`), with what is thin or stands out of it drawn
//! round its own path from inside the skin: shanks and feet, ears, a tail, a fleece, a
//! hump, a dewlap and udder, all shaded smooth; hooves, horns, antlers, tusks and a
//! fringe with hard edges.

use shared::body::Layout;

use super::{Shaped, coat_shape, extras, features, head, humps, limb_of, shank, shell, skin};

pub(super) fn build(layout: &Layout) -> Shaped {
    let mut body = skin::build(layout);
    let (mut smooth, mut hard) = (Vec::new(), Vec::new());
    coat_shape::fleece(&mut smooth, layout);
    shell::shell(&mut hard, layout);
    humps::build(&mut smooth, layout);
    if let Some(shape) = layout.head.shape.filter(|_| layout.head.length > 0) {
        head::features(&mut smooth, &mut hard, layout, &shape);
        extras::build(&mut smooth, layout);
    }
    for limb in layout.limbs() {
        if shank::has_shank(limb) {
            shank::build(&mut smooth, &mut hard, layout, limb);
        } else {
            // Limbs of the body it is changing from or into.
            limb_of(&mut hard, layout, limb);
        }
    }
    features::rear(&mut smooth, layout);
    body.add_smooth(smooth);
    body.add_hard(hard);
    body
}
