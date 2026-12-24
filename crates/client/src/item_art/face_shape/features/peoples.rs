//! Each people's face (`docs/context/client/models-howto.md`, "How peoples differ").

use shared::body::People;

use super::bumps::{Bump, bump};
use super::{Ears, Eyes, Features};

const BROWN: [u8; 3] = [94, 66, 40];
const WHITE: [u8; 3] = [228, 222, 212];

const HUMAN: Features = Features {
    jaw: 1.0,
    bumps: [&[], &[]],
    eyes: Eyes {
        size: 1.0,
        tilt: 0.0,
        iris: BROWN,
        white: WHITE,
    },
    brows: [1.0, 0.0],
    lips: [1.0, 1.0],
    ears: Ears {
        size: 1.0,
        reach: 1.0,
        out: 0.0,
        up: 1.0,
    },
    tusks: 1.0,
    hairline: [0.0, 0.0],
    beard: 1.0,
};

/// A child's: round cheeks, a button of a nose, big eyes and a small chin.
const HALFLING_FACE: [Bump; 4] = [
    bump((42.0, -26.0), (18.0, 14.0), [0.055, 0.0, 0.03]),
    bump((0.0, -6.0), (10.0, 6.0), [0.0, 0.0, -0.05]),
    bump((3.0, -18.0), (8.0, 4.5), [0.015, 0.0, 0.05]),
    bump((0.0, -52.0), (16.0, 8.0), [0.0, 0.05, 0.0]),
];

/// A great nose between a heavy brow and a square jaw.
const DWARF_FACE: [Bump; 5] = [
    bump((22.0, 8.0), (20.0, 5.5), [0.0, -0.02, 0.02]),
    bump((0.0, -13.0), (9.0, 7.0), [0.0, 0.0, 0.09]),
    bump((9.0, -18.0), (7.0, 5.0), [0.06, 0.0, 0.07]),
    bump((44.0, -16.0), (14.0, 9.0), [0.03, 0.0, 0.0]),
    bump((14.0, -50.0), (16.0, 9.0), [0.06, 0.0, 0.05]),
];

/// High cheekbones over a narrow jaw, and a straight thin nose.
const ELF_FACE: [Bump; 4] = [
    bump((48.0, -10.0), (13.0, 7.0), [0.04, 0.01, 0.03]),
    bump((46.0, -30.0), (16.0, 10.0), [-0.05, 0.0, -0.02]),
    bump((0.0, -8.0), (6.0, 8.0), [0.0, 0.0, 0.04]),
    bump((0.0, -52.0), (10.0, 8.0), [0.0, -0.02, 0.03]),
];

/// A shelf of a brow, a flat broad nose, and a jaw standing out under its tusks.
const ORC_FACE: [Bump; 6] = [
    bump((20.0, 8.0), (24.0, 6.0), [0.0, -0.03, 0.12]),
    bump((14.0, 40.0), (40.0, 16.0), [0.0, -0.03, -0.09]),
    bump((0.0, -12.0), (8.0, 8.0), [0.0, 0.0, -0.05]),
    bump((9.0, -19.0), (7.0, 5.0), [0.07, 0.0, 0.03]),
    bump((10.0, -42.0), (20.0, 9.0), [0.08, 0.0, 0.105]),
    bump((56.0, -36.0), (18.0, 14.0), [0.1, 0.0, 0.04]),
];

/// All nose and ears: hollow cheeks and a sharp chin.
const GOBLIN_FACE: [Bump; 6] = [
    bump((0.0, -15.0), (5.5, 6.0), [0.0, -0.06, 0.26]),
    bump((0.0, -7.0), (7.0, 5.0), [0.0, 0.0, 0.08]),
    bump((46.0, -28.0), (18.0, 12.0), [-0.09, 0.0, -0.05]),
    bump((50.0, -8.0), (12.0, 6.0), [0.05, 0.0, 0.03]),
    bump((0.0, -52.0), (9.0, 8.0), [0.0, -0.04, 0.075]),
    bump((20.0, 8.0), (18.0, 5.0), [0.0, 0.0, 0.05]),
];

/// Small features in a great heavy face.
const GIANT_FACE: [Bump; 5] = [
    bump((20.0, 9.0), (22.0, 6.0), [0.0, -0.02, 0.08]),
    bump((0.0, -14.0), (9.0, 7.0), [0.0, 0.0, 0.05]),
    bump((9.0, -18.0), (8.0, 5.0), [0.04, 0.0, 0.03]),
    bump((12.0, -48.0), (18.0, 10.0), [0.08, 0.0, 0.07]),
    bump((56.0, -34.0), (18.0, 14.0), [0.07, 0.0, 0.03]),
];

pub(super) const fn of(people: People) -> Features {
    match people {
        People::Human
        // Beasts' heads have none of this (`body/skin/beast_head.rs`).
        | People::Kobold
        | People::Lizardfolk
        | People::Minotaur
        | People::Birdfolk => HUMAN,
        People::Halfling => Features {
            jaw: 1.04,
            bumps: [&HALFLING_FACE, &[]],
            eyes: Eyes {
                size: 1.14,
                ..HUMAN.eyes
            },
            brows: [0.9, -3.0],
            ears: Ears {
                size: 1.1,
                out: 8.0,
                ..HUMAN.ears
            },
            hairline: [-4.0, -3.0],
            ..HUMAN
        },
        People::Dwarf => Features {
            jaw: 1.1,
            bumps: [&DWARF_FACE, &[]],
            eyes: Eyes {
                size: 0.9,
                ..HUMAN.eyes
            },
            brows: [1.9, 5.0],
            ears: Ears {
                size: 1.15,
                out: 6.0,
                ..HUMAN.ears
            },
            hairline: [-3.0, 0.0],
            beard: 1.5,
            ..HUMAN
        },
        People::Elf => Features {
            jaw: 0.9,
            bumps: [&ELF_FACE, &[]],
            eyes: Eyes {
                size: 1.08,
                tilt: 7.0,
                iris: [72, 104, 74],
                ..HUMAN.eyes
            },
            brows: [0.75, 5.0],
            lips: [0.92, 1.0],
            ears: Ears {
                size: 0.95,
                reach: 1.35,
                out: -10.0,
                up: 1.25,
            },
            hairline: [5.0, 3.0],
            ..HUMAN
        },
        People::Orc => Features {
            jaw: 1.2,
            bumps: [&ORC_FACE, &[]],
            eyes: Eyes {
                size: 0.82,
                tilt: 4.0,
                iris: [176, 112, 30],
                ..HUMAN.eyes
            },
            brows: [1.8, 10.0],
            lips: [1.35, 0.8],
            ears: Ears {
                size: 0.95,
                reach: 1.4,
                out: 4.0,
                up: 0.7,
            },
            tusks: 1.5,
            hairline: [9.0, 6.0],
            ..HUMAN
        },
        People::Goblin => Features {
            jaw: 0.86,
            bumps: [&GOBLIN_FACE, &[]],
            eyes: Eyes {
                size: 1.2,
                tilt: 9.0,
                iris: [206, 168, 34],
                white: [226, 214, 150],
            },
            brows: [1.0, 12.0],
            lips: [1.7, 0.6],
            ears: Ears {
                size: 1.15,
                reach: 1.75,
                out: 12.0,
                up: 0.35,
            },
            hairline: [8.0, 8.0],
            ..HUMAN
        },
        People::Giant => Features {
            jaw: 1.18,
            bumps: [&GIANT_FACE, &[]],
            eyes: Eyes {
                size: 0.82,
                ..HUMAN.eyes
            },
            brows: [1.5, 5.0],
            lips: [1.15, 0.8],
            ears: Ears {
                size: 0.95,
                ..HUMAN.ears
            },
            hairline: [2.0, 3.0],
            beard: 1.2,
            ..HUMAN
        },
    }
}
