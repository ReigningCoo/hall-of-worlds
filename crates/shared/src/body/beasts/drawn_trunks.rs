//! Trunks drawn by hand for beasts no mesh has, in the measured trunks' terms
//! (`shared::body::Measured`): rings in thousandths of the height at the withers,
//! along from the hip joints, with the belly's and the back's heights from the
//! ground.

use super::super::measured::{Measured, MeasuredRing};

const fn ring(along: i32, half: i32, belly: i32, back: i32) -> MeasuredRing {
    MeasuredRing {
        along,
        half,
        belly,
        back,
    }
}

/// A dragon's (dragons plan): held clear of the ground, deep in the chest, tucked up at
/// the loins, the back rising a little over the shoulders.
pub const DRAGON: Measured = Measured {
    source: "drawn by hand",
    hips: 760,
    shoulders: 1000,
    rings: [
        ring(-110, 150, 600, 900),
        ring(20, 240, 470, 965),
        ring(150, 262, 430, 985),
        ring(290, 258, 415, 975),
        ring(430, 272, 375, 975),
        ring(570, 296, 330, 990),
        ring(710, 306, 310, 1005),
        ring(850, 292, 325, 1015),
        ring(980, 235, 410, 1010),
        ring(1100, 165, 560, 990),
    ],
};

/// A reptile's (Bestiary plan PR 9): low, wide and flat, the belly close to the
/// ground on sprawled legs, the rump staying thick into the tail.
pub const REPTILE: Measured = Measured {
    source: "drawn by hand",
    hips: 700,
    shoulders: 991,
    rings: [
        ring(-93, 300, 380, 800),
        ring(37, 560, 220, 940),
        ring(167, 640, 180, 990),
        ring(298, 680, 160, 1010),
        ring(428, 700, 150, 1020),
        ring(558, 700, 150, 1020),
        ring(688, 680, 160, 1010),
        ring(818, 620, 190, 1000),
        ring(949, 520, 260, 980),
        ring(1079, 330, 420, 900),
    ],
};
