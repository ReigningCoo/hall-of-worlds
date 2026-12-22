//! Wild animals' heads drawn by hand, in the measured heads' terms (`drawn_heads.rs`).

use super::super::measured::MeasuredRing;
use super::super::measured_heads::MeasuredHead;
use super::super::rings::HEAD_RINGS;

const fn ring(along: i32, half: i32, belly: i32, back: i32) -> MeasuredRing {
    MeasuredRing {
        along,
        half,
        belly,
        back,
    }
}

const fn drawn(rings: [MeasuredRing; HEAD_RINGS]) -> MeasuredHead {
    MeasuredHead {
        source: "drawn by hand",
        length: 0,
        pitch: 0,
        rings,
    }
}

/// A lion's, a tiger's or a leopard's: a broad, low skull, the profile nearly straight
/// down to a deep, square muzzle with a strong chin.
pub const GREAT_CAT_HEAD: MeasuredHead = drawn([
    ring(-100, 20, -40, 40),
    ring(40, 325, -260, 320),
    ring(200, 375, -315, 350),
    ring(350, 335, -322, 318),
    ring(480, 245, -312, 246),
    ring(610, 196, -300, 190),
    ring(740, 190, -312, 176),
    ring(830, 166, -286, 150),
]);

/// A lynx's: a round skull and cheeks, and a short, blunt face.
pub const LYNX_HEAD: MeasuredHead = drawn([
    ring(-100, 20, -40, 40),
    ring(40, 365, -300, 360),
    ring(190, 425, -355, 385),
    ring(340, 400, -360, 345),
    ring(460, 290, -330, 255),
    ring(570, 215, -298, 185),
    ring(680, 190, -270, 152),
    ring(760, 155, -222, 118),
]);

/// A hare's: narrower than a rabbit's, with a deep, blunt muzzle.
pub const HARE_HEAD: MeasuredHead = drawn([
    ring(-100, 20, -40, 40),
    ring(40, 310, -260, 340),
    ring(190, 335, -300, 365),
    ring(340, 300, -310, 330),
    ring(480, 245, -298, 265),
    ring(610, 205, -272, 205),
    ring(730, 178, -238, 155),
    ring(810, 140, -180, 108),
]);

/// A brown bear's: a broad, domed skull, the face dished down to a square muzzle.
pub const BEAR_HEAD: MeasuredHead = drawn([
    ring(-130, 20, -60, 60),
    ring(20, 315, -270, 320),
    ring(170, 365, -320, 360),
    ring(320, 340, -320, 335),
    ring(460, 255, -295, 235),
    ring(600, 185, -260, 162),
    ring(740, 160, -238, 138),
    ring(850, 132, -200, 112),
]);

/// A spotted hyena's: heavy in the jaw, with a short, thick, blunt muzzle.
pub const HYENA_HEAD: MeasuredHead = drawn([
    ring(-120, 20, -40, 40),
    ring(20, 285, -290, 330),
    ring(160, 325, -330, 365),
    ring(310, 300, -330, 335),
    ring(460, 238, -305, 262),
    ring(600, 186, -276, 200),
    ring(740, 158, -245, 160),
    ring(845, 118, -190, 112),
]);

/// A bison's: a great broad wedge, widest over the eyes, narrowing to the muzzle.
pub const BISON_HEAD: MeasuredHead = drawn([
    ring(-125, 10, 30, 45),
    ring(15, 345, -290, 340),
    ring(155, 340, -300, 350),
    ring(295, 295, -290, 300),
    ring(435, 240, -270, 225),
    ring(575, 180, -250, 165),
    ring(715, 140, -215, 110),
    ring(855, 66, -140, 45),
]);

/// A deer's or an antelope's: a fine wedge, straight from the brow to a small muzzle.
pub const DEER_HEAD: MeasuredHead = drawn([
    ring(-120, 10, -40, 40),
    ring(20, 225, -205, 262),
    ring(160, 220, -225, 268),
    ring(300, 180, -215, 228),
    ring(440, 140, -195, 182),
    ring(580, 112, -172, 142),
    ring(720, 96, -150, 108),
    ring(850, 70, -112, 66),
]);
