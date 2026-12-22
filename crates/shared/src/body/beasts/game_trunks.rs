//! Grazing game's trunks and the wild boar's, drawn by hand in the measured trunks'
//! terms (`drawn_trunks.rs`), each ending in a ring as deep as the breast, for the neck
//! to grow out of.

use super::super::measured::{Measured, MeasuredRing};

const fn ring(along: i32, half: i32, belly: i32, back: i32) -> MeasuredRing {
    MeasuredRing {
        along,
        half,
        belly,
        back,
    }
}

/// A trunk with these rings, its hips and shoulders where the measured horse's are.
const fn horses(rings: [MeasuredRing; 10]) -> Measured {
    Measured {
        source: "drawn by hand from the horse's",
        hips: 800,
        shoulders: 812,
        rings,
    }
}

/// A trunk with these rings, its hips and shoulders where the measured cow's are.
const fn cows(rings: [MeasuredRing; 10]) -> Measured {
    Measured {
        source: "drawn by hand from the cow's",
        hips: 842,
        shoulders: 1003,
        rings,
    }
}

/// A red deer's: a straight back, a deep chest and a flank a little drawn up.
pub const DEER: Measured = horses([
    ring(-118, 0, 815, 825),
    ring(-11, 142, 640, 945),
    ring(104, 158, 600, 975),
    ring(219, 162, 568, 975),
    ring(334, 164, 540, 966),
    ring(449, 164, 518, 962),
    ring(565, 160, 504, 968),
    ring(680, 150, 502, 985),
    ring(795, 134, 520, 990),
    ring(930, 98, 610, 1000),
]);

/// An elk's (a wapiti's): a red deer's, thicker through the chest and the belly.
pub const ELK: Measured = horses([
    ring(-118, 0, 800, 812),
    ring(-11, 146, 620, 940),
    ring(104, 164, 578, 968),
    ring(219, 170, 542, 966),
    ring(334, 172, 512, 958),
    ring(449, 172, 490, 956),
    ring(565, 168, 476, 968),
    ring(680, 158, 474, 988),
    ring(795, 142, 494, 992),
    ring(930, 106, 585, 1000),
]);

/// An antelope's: slight and tight, the flank drawn well up, the rump as high as the
/// shoulders.
pub const ANTELOPE: Measured = horses([
    ring(-118, 0, 850, 860),
    ring(-11, 142, 690, 965),
    ring(104, 154, 655, 998),
    ring(219, 154, 625, 992),
    ring(334, 156, 592, 976),
    ring(449, 156, 566, 968),
    ring(565, 152, 550, 970),
    ring(680, 142, 548, 982),
    ring(795, 126, 566, 988),
    ring(930, 90, 660, 995),
]);

/// A bison's: narrow and low behind, the back climbing all the way to the great
/// shoulders its hump stands on.
pub const BISON: Measured = cows([
    ring(-130, 1, 690, 715),
    ring(-12, 142, 540, 835),
    ring(128, 166, 480, 880),
    ring(268, 178, 440, 892),
    ring(408, 188, 405, 902),
    ring(547, 198, 375, 920),
    ring(687, 206, 350, 948),
    ring(827, 208, 335, 975),
    ring(967, 192, 340, 970),
    ring(1107, 150, 420, 900),
]);

/// A wild boar's: narrow, highest over the shoulders and sloping down to the rump, the
/// chest far deeper than the flank.
pub const BOAR: Measured = cows([
    ring(-125, 1, 660, 695),
    ring(-12, 140, 520, 825),
    ring(128, 162, 468, 885),
    ring(268, 172, 436, 918),
    ring(408, 180, 408, 945),
    ring(547, 186, 380, 978),
    ring(687, 188, 356, 1010),
    ring(827, 184, 346, 1022),
    ring(967, 172, 366, 992),
    ring(1107, 142, 440, 910),
]);
