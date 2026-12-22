//! Kept animals' trunks where the measured cow's and horse's don't do, drawn by hand
//! from them in the same terms (`drawn_trunks.rs`): a pig's arched back, a buffalo's
//! low-slung barrel, a camel's drawn-up flank.

use super::super::measured::{Measured, MeasuredRing};

const fn ring(along: i32, half: i32, belly: i32, back: i32) -> MeasuredRing {
    MeasuredRing {
        along,
        half,
        belly,
        back,
    }
}

/// A pig's: long and round, the back arched over the loin, the belly hanging low and
/// level, the croup falling away to the tail.
pub const PIG: Measured = Measured {
    source: "drawn by hand from the cow's",
    hips: 842,
    shoulders: 1003,
    rings: [
        ring(-190, 1, 760, 800),
        ring(-40, 205, 500, 985),
        ring(115, 250, 400, 1060),
        ring(265, 270, 345, 1095),
        ring(410, 280, 315, 1100),
        ring(550, 278, 310, 1085),
        ring(690, 268, 322, 1060),
        ring(830, 255, 340, 1030),
        ring(970, 235, 370, 1005),
        ring(1107, 170, 440, 975),
    ],
};

/// A water buffalo's: a great barrel slung low between short legs, the back rising a
/// little to the shoulders, the croup sloping down.
pub const WATER_BUFFALO: Measured = Measured {
    source: "drawn by hand from the cow's",
    hips: 842,
    shoulders: 1003,
    rings: [
        ring(-152, 1, 790, 800),
        ring(-12, 200, 545, 985),
        ring(128, 230, 440, 1025),
        ring(268, 248, 375, 1015),
        ring(408, 255, 338, 1005),
        ring(547, 252, 328, 1008),
        ring(687, 236, 334, 1022),
        ring(827, 212, 338, 1035),
        ring(967, 205, 335, 1010),
        ring(1107, 95, 470, 960),
    ],
};

/// A goat's: narrow and deep, its belly hanging lowest in the middle, a straight back
/// and a short, steep croup.
pub const GOAT: Measured = Measured {
    source: "drawn by hand from the cow's",
    hips: 842,
    shoulders: 1003,
    rings: [
        ring(-140, 1, 800, 815),
        ring(-12, 158, 610, 965),
        ring(128, 178, 540, 1010),
        ring(268, 192, 478, 1008),
        ring(408, 196, 440, 1000),
        ring(547, 188, 428, 996),
        ring(687, 170, 430, 1000),
        ring(827, 150, 425, 1012),
        ring(967, 142, 420, 985),
        ring(1107, 72, 540, 960),
    ],
};

/// A horse's as our horses are: the measured one's, better filled at the flank and the
/// loin, where the mesh's is a lean racer's.
pub const HORSE: Measured = Measured {
    source: "drawn by hand from the horse's",
    hips: 800,
    shoulders: 812,
    rings: [
        ring(-127, 0, 845, 845),
        ring(-11, 180, 590, 975),
        ring(104, 194, 556, 992),
        ring(219, 190, 536, 982),
        ring(334, 186, 508, 960),
        ring(449, 182, 488, 950),
        ring(565, 176, 478, 960),
        ring(680, 168, 478, 984),
        ring(795, 152, 480, 1052),
        ring(935, 104, 640, 1100),
    ],
};

/// A donkey's: a horse's with a straight back, hardly any withers, a lower croup and a
/// rounder belly.
pub const DONKEY: Measured = Measured {
    source: "drawn by hand from the horse's",
    hips: 800,
    shoulders: 812,
    rings: [
        ring(-120, 0, 850, 852),
        ring(-11, 172, 602, 962),
        ring(104, 188, 548, 984),
        ring(219, 192, 510, 980),
        ring(334, 194, 482, 972),
        ring(449, 190, 468, 968),
        ring(565, 180, 466, 970),
        ring(680, 166, 474, 984),
        ring(795, 146, 484, 1012),
        ring(935, 102, 630, 1056),
    ],
};

/// A camel's: a deep chest, the belly drawn up hard to a narrow flank and a low, short
/// croup, the neck leaving low on the breast.
pub const CAMEL: Measured = Measured {
    source: "drawn by hand from the horse's",
    hips: 800,
    shoulders: 812,
    rings: [
        ring(-118, 0, 790, 800),
        ring(-11, 118, 668, 905),
        ring(104, 142, 622, 950),
        ring(219, 160, 574, 976),
        ring(334, 170, 536, 988),
        ring(449, 172, 508, 992),
        ring(565, 166, 490, 990),
        ring(680, 152, 484, 976),
        ring(795, 132, 500, 940),
        ring(920, 74, 570, 850),
    ],
};

/// A llama's: a level back from the withers to a rounded croup, the
/// belly nearly level too.
pub const LLAMA: Measured = Measured {
    source: "drawn by hand from the horse's",
    hips: 800,
    shoulders: 812,
    rings: [
        ring(-127, 0, 800, 810),
        ring(-11, 160, 612, 960),
        ring(104, 178, 566, 992),
        ring(219, 184, 534, 996),
        ring(334, 186, 512, 992),
        ring(449, 183, 500, 990),
        ring(565, 176, 496, 992),
        ring(680, 164, 500, 996),
        ring(795, 146, 524, 1000),
        ring(930, 112, 610, 1012),
    ],
};

/// An alpaca's: a round back, highest over the loin, falling to a full rump behind and
/// gently to low withers, the neck growing straight out of the shoulders.
pub const ALPACA: Measured = Measured {
    source: "drawn by hand from the llama's",
    hips: 800,
    shoulders: 812,
    rings: [
        ring(-135, 0, 760, 790),
        ring(-11, 164, 600, 972),
        ring(104, 184, 556, 1022),
        ring(219, 190, 528, 1040),
        ring(334, 192, 512, 1038),
        ring(449, 189, 502, 1024),
        ring(565, 182, 498, 1006),
        ring(680, 170, 500, 990),
        ring(795, 152, 516, 978),
        ring(930, 118, 590, 975),
    ],
};

/// A reindeer's: a thick, level body, a little higher at the shoulders than behind,
/// its neck carried low.
pub const REINDEER: Measured = Measured {
    source: "drawn by hand from the horse's",
    hips: 800,
    shoulders: 812,
    rings: [
        ring(-122, 0, 820, 830),
        ring(-11, 158, 620, 952),
        ring(104, 176, 570, 976),
        ring(219, 182, 530, 972),
        ring(334, 184, 500, 964),
        ring(449, 182, 482, 964),
        ring(565, 176, 474, 980),
        ring(680, 164, 474, 1004),
        ring(795, 146, 490, 1010),
        ring(930, 108, 580, 984),
    ],
};

/// A rabbit's, crouched: the back one long arch from low shoulders over the loin and
/// round the haunches to the tail.
pub const RABBIT: Measured = Measured {
    source: "drawn by hand",
    hips: 900,
    shoulders: 1000,
    rings: [
        ring(-235, 1, 440, 480),
        ring(-110, 250, 190, 900),
        ring(40, 320, 130, 1120),
        ring(200, 340, 130, 1210),
        ring(360, 330, 150, 1215),
        ring(520, 305, 175, 1160),
        ring(680, 280, 200, 1080),
        ring(840, 262, 225, 1005),
        ring(980, 235, 290, 960),
        ring(1080, 150, 440, 930),
    ],
};
