//! A fish (Bestiary plan PR 19): no limbs, a trunk narrow from side to side
//! and deep from back to belly, thickest a little ahead of its middle and
//! drawn in to a slender stalk at the tail, held level just off the bed
//! (`hover`), a head running straight on from it with no neck to speak of, and
//! fins (`Parts::fins`: one along the back, a pair behind the head and an
//! upright tail fin, drawn by the client). It swims in a wave running back
//! along its trunk (`Parts::slither` gives the client its chain of bones; the
//! fins make the wave a swimmer's) and lives only in the water (`swim`).

use super::super::Parts;
use super::super::layout::{Layout, MAX_LIMBS, Spine, Station};
use super::super::measured::MeasuredRing;
use super::super::measured_heads::MeasuredHead;
use super::super::rings::{HEAD_RINGS, RINGS, Ring};
use super::build::{head, neck};

/// A fish's measurements, in millimetres.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Fish {
    /// The trunk's length, from the tail fin's root to the back of the head.
    pub body: i32,
    /// The trunk's half width and half depth where it is thickest.
    pub girth: (i32, i32),
    /// How high its belly is over the bed where it is thickest.
    pub hover: i32,
    /// The head, as a beast's (`Fourfoot::head`): its length, its lean nose
    /// down and its outline (`FISH_HEAD` for most).
    pub head: (i32, i32, &'static MeasuredHead),
}

/// How thick each ring is beside the thickest, in hundredths, from the tail
/// fin's root (the slender stalk) to the head.
const TAPER: [i32; RINGS] = [24, 34, 50, 66, 80, 91, 98, 100, 95, 84];

fn share(value: i32, hundredths: i32) -> i32 {
    value * hundredths / 100
}

const fn ring(along: i32, half: i32, belly: i32, back: i32) -> MeasuredRing {
    MeasuredRing {
        along,
        half,
        belly,
        back,
    }
}

/// A fish's head, drawn by hand in the measured heads' terms (`drawn_heads`):
/// as deep as the trunk at the back and narrow, tapering evenly to a blunt
/// snout with the mouth at its tip.
pub const FISH_HEAD: MeasuredHead = MeasuredHead {
    source: "drawn by hand",
    length: 0,
    pitch: 0,
    rings: [
        ring(-80, 20, -60, 60),
        ring(20, 250, -430, 430),
        ring(160, 240, -410, 400),
        ring(300, 220, -370, 350),
        ring(450, 190, -310, 290),
        ring(600, 150, -240, 220),
        ring(750, 105, -165, 150),
        ring(880, 50, -80, 70),
    ],
};

const _: () = assert!(FISH_HEAD.rings.len() == HEAD_RINGS);

impl Fish {
    /// Its layout: a level trunk held `hover` over the bed, centred on its
    /// middle, with no limbs.
    pub fn layout(&self, parts: Parts) -> Layout {
        let (across, deep) = self.girth;
        let station = |along: i32, hundredths: i32| Station {
            along,
            half: (share(across, hundredths), share(deep, hundredths)),
        };
        let last = (RINGS - 1) as i32;
        // Rings round the spine's line, as deep above it as below.
        let rings = std::array::from_fn(|at| {
            let thick = TAPER[at];
            Ring {
                along: self.body * at as i32 / last,
                half: share(across, thick),
                belly: share(deep, thick),
                back: share(deep, thick),
            }
        });
        let head_on = (self.head.0, self.head.1, self.head.2);
        Layout {
            spine: Spine {
                base: [0, self.hover + deep, -self.body / 2],
                pitch: 90,
                hips: station(0, TAPER[0]),
                waist: station(share(self.body, 40), 80),
                chest: station(share(self.body, 75), 100),
                shoulders: share(self.body, 90),
                neck_base: self.body,
                rings,
            },
            // No neck to speak of: the head runs straight on, level.
            neck: neck((share(self.head.0, 5), 90, share(deep, 80))),
            head: head(head_on),
            limbs: [None; MAX_LIMBS],
            parts,
            upper: None,
        }
    }
}
