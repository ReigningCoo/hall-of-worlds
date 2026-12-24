//! Mute swans and their cygnets.

use super::water::GOOSE;
use super::{Beak, Build, Eye, Kind, Legs, Tail, Wing};

const BLACK: [u8; 3] = [32, 30, 32];

/// Deep and heavy, its folded wings heaped over its back, its long neck nearly upright, an
/// orange bill with a knob over it, black round its base and to its eyes, black legs and a pointed tail.
pub(super) const MUTE_SWAN: Kind = Kind {
    body: Build {
        breast: 1.1,
        chesty: 1.2,
        wide: 1.1,
        neck: 1.1,
        root: 1.0,
        taper: 2.8,
        back: 1.45,
        sway: 0.06,
        skull: [0.8, 0.85, 1.0],
        ..GOOSE.body
    },
    beak: Beak {
        long: 0.78,
        deep: 0.2,
        wide: 0.13,
        colour: [232, 112, 36],
        tip: BLACK,
        cere: Some(BLACK),
        ..GOOSE.beak
    },
    eye: Eye {
        size: 0.055,
        iris: [48, 34, 26],
        ring: Some(BLACK),
        ..GOOSE.eye
    },
    ruff: None,
    mask: Some(BLACK),
    legs: Legs {
        colour: [48, 46, 48],
        thick: 1.15,
        claws: 0.6,
    },
    tail: Tail {
        long: 1.35,
        wide: 0.34,
        spread: 0.14,
        wedge: 0.6,
        ..GOOSE.tail
    },
    wing: Wing {
        arm: 1.05,
        tip: -0.62,
        broad: -0.25,
        round: 0.2,
        fingers: 0.1,
        swept: 0.1,
        bars: false,
        even: true,
    },
};

/// A cygnet or a half-grown one: its bill slate grey with no knob, its legs grey.
pub(super) const CYGNET: Kind = Kind {
    body: Build {
        neck: 1.1,
        back: 1.1,
        sway: 0.05,
        ..MUTE_SWAN.body
    },
    beak: Beak {
        long: 0.64,
        colour: [96, 100, 112],
        tip: [44, 44, 50],
        cere: Some([44, 44, 50]),
        ..MUTE_SWAN.beak
    },
    eye: Eye {
        size: 0.07,
        ring: Some([44, 44, 50]),
        ..MUTE_SWAN.eye
    },
    mask: None,
    legs: Legs {
        colour: [92, 94, 100],
        ..MUTE_SWAN.legs
    },
    ..MUTE_SWAN
};
