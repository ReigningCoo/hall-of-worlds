//! The bat: a furry body like a bird's in one skin with a round head, a short snout and
//! great ears, small clawed feet, and wings of bare skin (`membrane.rs`) folded and
//! opened by the same bones as a bird's.

use shared::body::{Layout, Side};

use super::super::{Shaped, Skin, details};
use super::feet;
use super::kinds::{Beak, Build, Eye, Kind, Legs, Tail, Wing};

const TOES: [u8; 3] = [74, 58, 50];

/// The parts of a bird a bat has (it has no beak or tail).
pub(super) const BAT: Kind = Kind {
    body: Build {
        breast: 0.9,
        chesty: 1.1,
        wide: 0.94,
        neck: 0.95,
        root: 0.95,
        taper: 1.6,
        throat: 0.0,
        back: 1.0,
        sway: 0.0,
        skull: [1.0; 3],
        boots: 0.0,
    },
    beak: Beak {
        long: 0.0,
        deep: 0.0,
        wide: 0.0,
        hook: 0.0,
        flat: false,
        colour: TOES,
        tip: TOES,
        cere: None,
    },
    eye: Eye {
        size: 0.0,
        iris: TOES,
        ring: None,
        brow: false,
        disc: false,
    },
    ruff: None,
    mask: None,
    legs: Legs {
        colour: TOES,
        thick: 0.8,
        claws: 1.3,
    },
    tail: Tail {
        long: 0.0,
        wide: 0.0,
        spread: 0.0,
        wedge: 0.0,
        light: [255; 3],
    },
    wing: Wing {
        arm: 1.25,
        tip: -0.42,
        broad: 0.0,
        round: 0.1,
        fingers: 0.0,
        swept: 0.1,
        bars: false,
        even: false,
    },
};

/// The skin and its ears.
pub(in crate::item_art::body) fn build(layout: &Layout) -> Shaped {
    let mut body = Skin::whole(layout).surface().0;
    if let Some(shape) = layout.head.shape.filter(|_| layout.head.length > 0) {
        body.add_smooth(details::ears(layout, &shape));
    }
    body
}

/// Its feet; its face is as an animal's (`details.rs`).
pub(in crate::item_art::body) fn toes(details: &mut Shaped, layout: &Layout) {
    for leg in layout.limbs().filter(|leg| leg.side == Side::Left) {
        feet::build(details, layout, leg);
    }
}
