//! Ducks and geese.

use super::kept::CHICKEN;
use super::{Beak, Build, Eye, Kind, Legs, Tail, Wing};

const ORANGE: [u8; 3] = [224, 128, 40];

/// Long and low, its neck thin out of a full breast, with a broad flat bill.
pub(super) const DUCK: Kind = Kind {
    body: Build {
        breast: 1.12,
        chesty: 1.2,
        wide: 1.12,
        neck: 0.92,
        root: 0.95,
        taper: 2.6,
        throat: 0.0,
        back: 1.0,
        sway: 0.07,
        skull: [0.95, 1.0, 1.1],
        boots: 0.0,
    },
    beak: Beak {
        long: 0.72,
        deep: 0.17,
        wide: 0.16,
        hook: 0.0,
        flat: true,
        colour: [222, 164, 48],
        tip: [120, 92, 52],
        cere: None,
    },
    eye: Eye {
        size: 0.075,
        iris: [58, 36, 24],
        ring: None,
        ..CHICKEN.eye
    },
    ruff: None,
    mask: None,
    legs: Legs {
        colour: ORANGE,
        thick: 1.15,
        claws: 0.6,
    },
    tail: Tail {
        long: 1.2,
        wide: 0.34,
        spread: 0.16,
        wedge: 0.3,
        light: [236, 226, 206],
    },
    wing: Wing {
        arm: 0.92,
        tip: -0.5,
        broad: 0.2,
        round: 0.0,
        fingers: 0.0,
        swept: 0.3,
        bars: false,
        even: false,
    },
};

/// Broad and heavy, its face bare and red, with a wide tail.
pub(super) const MUSCOVY_DUCK: Kind = Kind {
    body: Build {
        breast: 1.05,
        wide: 1.15,
        neck: 1.05,
        taper: 2.2,
        skull: [1.0, 0.95, 1.1],
        ..DUCK.body
    },
    beak: Beak {
        long: 0.56,
        colour: [206, 134, 116],
        tip: [226, 206, 188],
        cere: Some([176, 40, 36]),
        ..DUCK.beak
    },
    eye: Eye {
        iris: [196, 148, 60],
        ring: Some([176, 40, 36]),
        ..DUCK.eye
    },
    ruff: None,
    mask: None,
    legs: Legs {
        colour: [84, 78, 70],
        ..DUCK.legs
    },
    tail: Tail {
        long: 1.25,
        wide: 0.42,
        spread: 0.26,
        wedge: 0.12,
        ..DUCK.tail
    },
    wing: Wing {
        arm: 0.95,
        broad: 0.1,
        round: 0.3,
        ..DUCK.wing
    },
};

/// Deep-bodied, with a long neck held up and a stout orange bill.
pub(super) const GOOSE: Kind = Kind {
    body: Build {
        breast: 1.12,
        chesty: 1.05,
        wide: 1.12,
        neck: 0.95,
        root: 0.95,
        taper: 3.6,
        sway: 0.045,
        skull: [0.92, 0.95, 1.1],
        ..DUCK.body
    },
    beak: Beak {
        long: 0.7,
        deep: 0.22,
        wide: 0.13,
        colour: ORANGE,
        tip: [236, 208, 170],
        ..DUCK.beak
    },
    eye: Eye {
        size: 0.065,
        iris: [70, 92, 128],
        ring: Some(ORANGE),
        ..DUCK.eye
    },
    ruff: None,
    mask: None,
    legs: Legs {
        colour: ORANGE,
        thick: 1.2,
        claws: 0.6,
    },
    tail: Tail {
        long: 1.1,
        wide: 0.32,
        spread: 0.2,
        wedge: 0.12,
        ..DUCK.tail
    },
    wing: Wing {
        arm: 1.05,
        tip: -0.55,
        broad: 0.14,
        round: 0.1,
        fingers: 0.15,
        swept: 0.12,
        bars: false,
        even: false,
    },
};
