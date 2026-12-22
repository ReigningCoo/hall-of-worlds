//! A four-legged animal's body, and a taur's lower one: one smooth skin for its trunk,
//! neck, head and upper legs (`skin.rs`), with what is thin or stands out of it drawn
//! round its own path from inside the skin: shanks and paws (`shank.rs`), ears, a fringe,
//! a tail and teats, all shaded smooth. What has colours of its own (eyes, horns, hooves)
//! is drawn apart (`details.rs`).

use shared::body::Layout;

use super::{Shaped, Skin, details, extras, features, fringe, limb_of, ruff, shank, shell};

pub(super) fn build(layout: &Layout) -> Shaped {
    let skin = Skin::whole(layout);
    let (mut body, cube) = skin.surface();
    let (mut smooth, mut hard) = (Vec::new(), Vec::new());
    shell::shell(&mut hard, layout);
    if let Some(shape) = layout.head.shape.filter(|_| layout.head.length > 0) {
        smooth.extend(details::ears(layout, &shape));
        fringe::over_brow(&mut smooth, layout, &shape);
    }
    ruff::build(&mut smooth, layout);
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
