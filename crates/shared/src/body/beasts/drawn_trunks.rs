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

/// A rabbit's, crouched: a big round rump rising well above the shoulders, the
/// back arching down to a short chest close to the ground.
pub const RABBIT: Measured = Measured {
    source: "drawn by hand",
    hips: 900,
    shoulders: 1000,
    rings: [
        ring(-200, 1, 500, 540),
        ring(-80, 340, 130, 1080),
        ring(60, 400, 90, 1300),
        ring(220, 400, 100, 1350),
        ring(380, 360, 140, 1280),
        ring(540, 310, 190, 1170),
        ring(700, 280, 230, 1070),
        ring(860, 270, 250, 1000),
        ring(980, 240, 300, 990),
        ring(1080, 120, 520, 960),
    ],
};

/// A spotted hyena's (Bestiary plan PR 8): the dog's trunk, its back sloping
/// down from high, deep shoulders to a low rump, the chest deep and the flank
/// drawn up.
pub const HYENA: Measured = Measured {
    source: "drawn by hand",
    hips: 820,
    shoulders: 991,
    rings: [
        ring(-93, 2, 760, 770),
        ring(37, 175, 640, 860),
        ring(167, 155, 625, 895),
        ring(298, 130, 610, 935),
        ring(428, 135, 565, 970),
        ring(558, 150, 525, 1005),
        ring(688, 165, 500, 1035),
        ring(818, 185, 490, 1070),
        ring(949, 185, 535, 1160),
        ring(1079, 110, 820, 1270),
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
