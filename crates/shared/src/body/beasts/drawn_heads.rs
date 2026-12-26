//! Heads drawn by hand for beasts no mesh has, in the measured heads' terms: rings
//! in thousandths of the head's length from the back of the skull to the nose, a
//! ring's `belly` and `back` how far up from the head's line its underside and top
//! are (an underside below the line is negative).

use super::super::measured::MeasuredRing;
use super::super::measured_heads::{MeasuredHead, REPTILE_HEAD};
use super::super::rings::HEAD_RINGS;

const fn ring(along: i32, half: i32, belly: i32, back: i32) -> MeasuredRing {
    MeasuredRing {
        along,
        half,
        belly,
        back,
    }
}

/// A sheep's or a goat's: a narrow skull, a long face with a gently rounded
/// (Roman) nose, and a narrow muzzle.
pub const SHEEP_HEAD: MeasuredHead = MeasuredHead {
    source: "drawn by hand",
    length: 0,
    pitch: 0,
    rings: [
        ring(-120, 10, -40, 40),
        ring(20, 250, -220, 290),
        ring(160, 235, -230, 295),
        ring(300, 195, -230, 250),
        ring(440, 155, -220, 205),
        ring(580, 120, -200, 160),
        ring(720, 95, -170, 110),
        ring(850, 60, -110, 55),
    ],
};

/// A pig's: broad jowls hanging low at the back, the face dished down to a short,
/// thick snout ending in a flat round disc.
pub const PIG_HEAD: MeasuredHead = MeasuredHead {
    source: "drawn by hand",
    length: 0,
    pitch: 0,
    rings: [
        ring(-140, 20, -60, 60),
        ring(0, 350, -370, 335),
        ring(150, 362, -380, 325),
        ring(300, 318, -335, 262),
        ring(450, 250, -272, 178),
        ring(600, 198, -218, 120),
        ring(750, 172, -190, 104),
        ring(870, 166, -180, 106),
    ],
};

/// A wild boar's: a long wedge, its top straight from the brow to the disc of its nose.
pub const BOAR_HEAD: MeasuredHead = MeasuredHead {
    source: "drawn by hand",
    length: 0,
    pitch: 0,
    rings: [
        ring(-140, 20, -60, 60),
        ring(0, 330, -360, 320),
        ring(150, 320, -340, 290),
        ring(300, 260, -270, 235),
        ring(450, 212, -228, 186),
        ring(600, 176, -192, 146),
        ring(750, 150, -164, 124),
        ring(860, 138, -146, 114),
    ],
};

/// A camel's, a llama's or an alpaca's: a rounded skull, a long face of even
/// depth and a blunt, drooping muzzle with a split upper lip.
pub const CAMEL_HEAD: MeasuredHead = MeasuredHead {
    source: "drawn by hand",
    length: 0,
    pitch: 0,
    rings: [
        ring(-120, 10, -40, 40),
        ring(20, 240, -200, 290),
        ring(160, 230, -215, 305),
        ring(300, 185, -205, 235),
        ring(440, 150, -190, 175),
        ring(580, 130, -185, 140),
        ring(720, 125, -180, 120),
        ring(850, 110, -150, 95),
    ],
};

/// An alpaca's: a camel's, shorter in the face, with a deep, blunt muzzle.
pub const ALPACA_HEAD: MeasuredHead = MeasuredHead {
    source: "drawn by hand from the camel's",
    length: 0,
    pitch: 0,
    rings: [
        ring(-120, 10, -40, 40),
        ring(20, 270, -230, 310),
        ring(160, 280, -260, 330),
        ring(300, 240, -270, 280),
        ring(430, 195, -260, 200),
        ring(560, 170, -245, 150),
        ring(680, 155, -225, 115),
        ring(790, 130, -180, 75),
    ],
};

/// A mule's: long and narrow, with a straight face from the brow to a deep, blunt muzzle.
pub const MULE_HEAD: MeasuredHead = MeasuredHead {
    source: "drawn by hand from the horse's",
    length: 0,
    pitch: 0,
    rings: [
        ring(-270, 10, -140, -90),
        ring(-140, 130, -165, 50),
        ring(0, 150, -180, 225),
        ring(130, 178, -188, 315),
        ring(280, 160, -160, 300),
        ring(440, 122, -132, 245),
        ring(600, 112, -140, 185),
        ring(745, 100, -150, 105),
    ],
};

/// A rabbit's: a round skull wide at the cheeks, big eyes, and a short, blunt,
/// deep muzzle.
pub const RABBIT_HEAD: MeasuredHead = MeasuredHead {
    source: "drawn by hand",
    length: 0,
    pitch: 0,
    rings: [
        ring(-100, 20, -40, 40),
        ring(40, 360, -300, 360),
        ring(200, 380, -330, 380),
        ring(360, 340, -320, 330),
        ring(520, 280, -290, 260),
        ring(680, 220, -250, 200),
        ring(800, 170, -200, 150),
        ring(880, 120, -150, 100),
    ],
};

/// A duck's or a goose's: a round skull on a slim neck, the forehead sloping
/// down to a flat face at the head's line, where the bill (`Snout::Bill`) is
/// drawn on past it.
pub const DUCK_HEAD: MeasuredHead = MeasuredHead {
    source: "drawn by hand",
    length: 0,
    pitch: 0,
    rings: [
        ring(-250, 60, 150, 400),
        ring(-100, 300, 20, 600),
        ring(50, 360, 0, 660),
        ring(200, 350, 0, 640),
        ring(350, 300, 10, 560),
        ring(500, 230, 20, 450),
        ring(620, 180, 20, 370),
        ring(720, 140, 30, 300),
    ],
};

/// A big cat's or a lynx's: a round skull broad at the cheekbones, big eyes
/// under a high brow, and a short, square muzzle.
pub const CAT_HEAD: MeasuredHead = MeasuredHead {
    source: "drawn by hand",
    length: 0,
    pitch: 0,
    rings: [
        ring(-100, 20, -40, 40),
        ring(40, 330, -250, 330),
        ring(200, 390, -300, 370),
        ring(360, 370, -310, 340),
        ring(520, 290, -280, 260),
        ring(660, 210, -250, 170),
        ring(790, 175, -230, 130),
        ring(880, 130, -180, 100),
    ],
};

/// A head of another's outline drawn out: each ring this many thousandths as
/// wide and as deep against its length, so it is longer for its size.
const fn stretched(head: MeasuredHead, wide: i32, deep: i32) -> MeasuredHead {
    let mut rings = head.rings;
    let mut at = 0;
    while at < HEAD_RINGS {
        let was = rings[at];
        rings[at] = ring(
            was.along,
            was.half * wide / 1000,
            was.belly * deep / 1000,
            was.back * deep / 1000,
        );
        at += 1;
    }
    MeasuredHead {
        source: "drawn by hand from the reptile's",
        rings,
        ..head
    }
}

/// A crocodile's: the reptile's muzzle drawn out long, narrow and flat.
pub const CROCODILE_HEAD: MeasuredHead = stretched(REPTILE_HEAD, 520, 380);

/// A monitor's: the reptile's, longer and slimmer.
pub const LIZARD_HEAD: MeasuredHead = stretched(REPTILE_HEAD, 680, 560);

/// A drake's: the reptile's, longer and flatter, still heavy in the jaw.
pub const DRAKE_HEAD: MeasuredHead = stretched(REPTILE_HEAD, 760, 640);

/// A tortoise's: the reptile's a little drawn out, blunt and rounded.
pub const TORTOISE_HEAD: MeasuredHead = stretched(REPTILE_HEAD, 850, 760);

/// A viper's (Bestiary plan PR 13): the reptile's broad and flat, the jaws
/// wide behind the eyes.
pub const VIPER_HEAD: MeasuredHead = stretched(REPTILE_HEAD, 900, 420);

/// A python's: the reptile's narrower and flat.
pub const PYTHON_HEAD: MeasuredHead = stretched(REPTILE_HEAD, 620, 460);
