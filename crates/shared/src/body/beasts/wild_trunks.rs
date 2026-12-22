//! Hunters' trunks, drawn by hand in the measured trunks' terms (`drawn_trunks.rs`):
//! the measured dog's back rises into a hump at the rump and another at the neck, where a
//! wolf's is level, a cat's long and low and a bear's highest over the shoulders.
//! Each ends in a ring as deep as the breast, for the neck to grow out of.

use super::super::measured::{Measured, MeasuredRing};

const fn ring(along: i32, half: i32, belly: i32, back: i32) -> MeasuredRing {
    MeasuredRing {
        along,
        half,
        belly,
        back,
    }
}

/// A trunk with these rings, its hips and shoulders where the measured dog's are.
const fn dogs(rings: [MeasuredRing; 10]) -> Measured {
    Measured {
        source: "drawn by hand from the dog's",
        hips: 908,
        shoulders: 991,
        rings,
    }
}

/// A wolf's: a level back, a little higher over the shoulders, a deep narrow chest and
/// a drawn-up flank.
pub const WOLF: Measured = dogs([
    ring(-125, 1, 770, 800),
    ring(-15, 112, 650, 915),
    ring(115, 122, 632, 955),
    ring(245, 114, 622, 960),
    ring(380, 116, 580, 956),
    ring(515, 124, 530, 956),
    ring(650, 128, 500, 956),
    ring(790, 130, 478, 972),
    ring(930, 124, 486, 975),
    ring(1085, 104, 575, 962),
]);

/// A wild dog's or a jackal's: a wolf's, leaner, the flank drawn up higher.
pub const WILD_DOG: Measured = dogs([
    ring(-120, 1, 790, 815),
    ring(-15, 116, 668, 930),
    ring(115, 126, 645, 968),
    ring(245, 116, 634, 972),
    ring(380, 118, 598, 966),
    ring(515, 132, 548, 962),
    ring(650, 142, 512, 968),
    ring(790, 142, 494, 984),
    ring(930, 130, 508, 988),
    ring(1085, 94, 610, 965),
]);

/// A great cat's: long and lithe, the back dipping a little between the loin and the
/// shoulder blades standing out of it, the belly hanging nearly level.
pub const CAT: Measured = dogs([
    ring(-125, 1, 740, 780),
    ring(-15, 124, 590, 915),
    ring(115, 138, 560, 962),
    ring(245, 134, 536, 962),
    ring(380, 134, 512, 944),
    ring(515, 138, 490, 932),
    ring(650, 142, 470, 938),
    ring(790, 144, 456, 972),
    ring(930, 134, 470, 978),
    ring(1085, 104, 560, 930),
]);

/// A tiger's: a great cat's, much thicker: wide through the ribs and shoulders, the
/// belly full, the back all but level from high shoulders to a rump that falls away.
pub const TIGER: Measured = dogs([
    ring(-125, 1, 700, 730),
    ring(-15, 146, 555, 878),
    ring(115, 164, 520, 936),
    ring(245, 162, 492, 948),
    ring(380, 162, 470, 944),
    ring(515, 166, 448, 942),
    ring(650, 174, 424, 952),
    ring(790, 184, 406, 982),
    ring(930, 178, 416, 1002),
    ring(1085, 142, 505, 976),
]);

/// A lynx's: short, the rump higher than the shoulders.
pub const LYNX: Measured = dogs([
    ring(-130, 1, 780, 820),
    ring(-15, 122, 640, 965),
    ring(115, 134, 610, 1000),
    ring(245, 132, 584, 990),
    ring(380, 134, 552, 964),
    ring(515, 140, 520, 945),
    ring(650, 146, 494, 942),
    ring(790, 146, 480, 954),
    ring(930, 136, 494, 950),
    ring(1085, 106, 580, 915),
]);

/// A brown bear's: a great barrel, highest in a hump over the shoulders, the back
/// falling away behind it and rounding down over the rump.
pub const BEAR: Measured = dogs([
    ring(-170, 1, 640, 680),
    ring(-40, 170, 480, 850),
    ring(105, 212, 410, 915),
    ring(245, 230, 370, 925),
    ring(380, 236, 346, 915),
    ring(515, 236, 334, 910),
    ring(650, 230, 330, 930),
    ring(790, 218, 336, 968),
    ring(930, 200, 360, 950),
    ring(1085, 160, 440, 880),
]);

/// A spotted hyena's: high, deep shoulders, the back sloping down from them to a low,
/// round rump.
pub const HYENA: Measured = dogs([
    ring(-120, 1, 670, 710),
    ring(-10, 132, 560, 850),
    ring(120, 148, 540, 885),
    ring(250, 150, 520, 900),
    ring(385, 154, 496, 908),
    ring(520, 160, 474, 930),
    ring(655, 164, 456, 958),
    ring(790, 164, 450, 992),
    ring(930, 150, 474, 1010),
    ring(1085, 112, 590, 1010),
]);

/// A hare's, sitting low: longer and slimmer than a rabbit's, the back one arch over
/// the loin.
pub const HARE: Measured = Measured {
    source: "drawn by hand from the rabbit's",
    hips: 900,
    shoulders: 1000,
    rings: [
        ring(-225, 1, 600, 640),
        ring(-110, 165, 460, 900),
        ring(40, 205, 410, 1030),
        ring(200, 212, 400, 1080),
        ring(360, 206, 400, 1080),
        ring(520, 198, 395, 1050),
        ring(680, 190, 385, 1010),
        ring(840, 180, 385, 985),
        ring(980, 160, 420, 980),
        ring(1080, 125, 500, 975),
    ],
};
