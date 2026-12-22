//! A four-legged animal's body, and a taur's lower one: one smooth skin for its trunk,
//! neck, head and upper legs (`skin.rs`), with what is thin or stands out of it drawn
//! round its own path from inside the skin: shanks and feet (`shank.rs`), ears, a tail
//! and teats, all shaded smooth; horns, antlers, tusks and a fringe with hard edges.

use shared::body::Layout;

use super::{Shaped, Skin, extras, features, head, limb_of, shank, shell};

pub(super) fn build(layout: &Layout) -> Shaped {
    let skin = Skin::whole(layout);
    let (mut body, cube) = skin.surface();
    let (mut smooth, mut hard) = (Vec::new(), Vec::new());
    shell::shell(&mut hard, layout);
    if let Some(shape) = layout.head.shape.filter(|_| layout.head.length > 0) {
        head::features(&mut smooth, &mut hard, layout, &shape);
    }
    extras::teats(&mut smooth, layout);
    shank::build(&mut body, layout, &skin, cube);
    // Limbs of the body it is changing from or into.
    for limb in layout.limbs().filter(|limb| !shank::has_shank(limb)) {
        limb_of(&mut hard, layout, limb);
    }
    features::rear(&mut smooth, layout);
    body.add_smooth(smooth);
    body.add_hard(hard);
    body
}
