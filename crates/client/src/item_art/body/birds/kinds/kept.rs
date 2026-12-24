//! Fowls, pigeons and quail.

use super::{Beak, Build, Eye, Kind, Legs, Tail, Wing};

const HORN: [u8; 3] = [206, 156, 72];
const YELLOW: [u8; 3] = [214, 164, 62];

/// Deep and upright, its tail held high, on stout legs, with short round wings.
pub(super) const CHICKEN: Kind = Kind {
    body: Build {
        breast: 1.1,
        chesty: 1.1,
        wide: 1.0,
        neck: 1.0,
        root: 1.0,
        taper: 1.7,
        throat: 0.0,
        back: 1.0,
        sway: 0.03,
        skull: [0.92, 0.95, 1.0],
        boots: 0.0,
    },
    beak: Beak {
        long: 0.34,
        deep: 0.13,
        wide: 0.11,
        hook: 0.45,
        flat: false,
        colour: HORN,
        tip: [226, 194, 128],
        cere: None,
    },
    eye: Eye {
        size: 0.085,
        iris: [206, 112, 38],
        ring: Some([196, 58, 48]),
        brow: false,
        disc: false,
    },
    ruff: None,
    mask: None,
    legs: Legs {
        colour: YELLOW,
        thick: 1.15,
        claws: 1.0,
    },
    tail: Tail {
        long: 1.0,
        wide: 0.3,
        spread: 0.3,
        wedge: 0.06,
        light: [222, 206, 172],
    },
    wing: Wing {
        arm: 0.72,
        tip: -0.2,
        broad: 0.0,
        round: 0.8,
        fingers: 0.1,
        swept: 0.0,
        bars: false,
        even: false,
    },
};

/// A great deep breast, a small head on a thin neck and long strong legs.
pub(super) const TURKEY: Kind = Kind {
    body: Build {
        breast: 1.18,
        chesty: 1.25,
        neck: 0.8,
        root: 1.0,
        taper: 2.8,
        sway: 0.07,
        skull: [0.8, 0.8, 0.95],
        ..CHICKEN.body
    },
    beak: Beak {
        long: 0.36,
        colour: [204, 178, 132],
        tip: [228, 212, 178],
        ..CHICKEN.beak
    },
    eye: Eye {
        size: 0.065,
        iris: [74, 48, 32],
        ring: None,
        ..CHICKEN.eye
    },
    ruff: None,
    mask: None,
    legs: Legs {
        colour: [172, 124, 112],
        thick: 1.1,
        ..CHICKEN.legs
    },
    tail: Tail {
        light: [214, 150, 244],
        ..CHICKEN.tail
    },
    wing: Wing {
        arm: 0.78,
        tip: -0.24,
        fingers: 0.3,
        ..CHICKEN.wing
    },
};

/// Hump-backed, with a tiny bare head on a thin neck and a drooping tail.
pub(super) const GUINEAFOWL: Kind = Kind {
    body: Build {
        breast: 1.12,
        chesty: 1.0,
        wide: 1.08,
        neck: 0.72,
        root: 1.0,
        taper: 2.6,
        sway: 0.05,
        skull: [0.8, 0.82, 1.0],
        ..CHICKEN.body
    },
    beak: Beak {
        long: 0.29,
        deep: 0.15,
        colour: [186, 92, 68],
        tip: [206, 180, 140],
        ..CHICKEN.beak
    },
    eye: Eye {
        size: 0.09,
        iris: [70, 42, 30],
        ring: None,
        ..CHICKEN.eye
    },
    ruff: None,
    mask: None,
    legs: Legs {
        colour: [74, 70, 72],
        thick: 1.0,
        claws: 0.9,
    },
    tail: Tail {
        long: 0.9,
        ..CHICKEN.tail
    },
    wing: Wing {
        arm: 0.8,
        tip: -0.3,
        ..CHICKEN.wing
    },
};

/// A full round breast under a small round head, short red legs, and pointed wings with
/// two dark bars.
pub(super) const PIGEON: Kind = Kind {
    body: Build {
        breast: 1.1,
        chesty: 1.12,
        wide: 1.1,
        neck: 1.0,
        root: 1.24,
        taper: 1.9,
        skull: [1.0, 0.98, 1.05],
        ..CHICKEN.body
    },
    beak: Beak {
        long: 0.44,
        deep: 0.1,
        wide: 0.08,
        hook: 0.3,
        colour: [62, 58, 62],
        tip: [92, 88, 90],
        cere: Some([226, 222, 214]),
        ..CHICKEN.beak
    },
    eye: Eye {
        size: 0.09,
        iris: [214, 96, 34],
        ring: None,
        ..CHICKEN.eye
    },
    ruff: None,
    mask: None,
    legs: Legs {
        colour: [196, 74, 74],
        thick: 1.15,
        claws: 0.7,
    },
    tail: Tail {
        long: 1.0,
        wide: 0.34,
        spread: 0.2,
        wedge: 0.08,
        light: [230, 222, 96],
    },
    wing: Wing {
        arm: 1.05,
        tip: -0.66,
        broad: 0.1,
        round: 0.0,
        fingers: 0.0,
        swept: 0.35,
        bars: true,
        even: false,
    },
};

/// A round ball of a bird with next to no tail.
pub(super) const QUAIL: Kind = Kind {
    body: Build {
        breast: 1.08,
        chesty: 1.05,
        wide: 1.1,
        neck: 1.05,
        root: 1.12,
        taper: 1.7,
        sway: 0.0,
        skull: [0.8, 0.82, 0.95],
        ..CHICKEN.body
    },
    beak: Beak {
        long: 0.22,
        deep: 0.09,
        wide: 0.08,
        colour: [82, 74, 66],
        tip: [110, 100, 88],
        ..CHICKEN.beak
    },
    eye: Eye {
        size: 0.08,
        iris: [92, 54, 30],
        ring: None,
        ..CHICKEN.eye
    },
    ruff: None,
    mask: None,
    legs: Legs {
        colour: [206, 164, 132],
        thick: 1.1,
        claws: 0.8,
    },
    tail: Tail {
        long: 0.7,
        ..CHICKEN.tail
    },
    wing: Wing {
        arm: 0.9,
        tip: -0.4,
        broad: 0.05,
        round: 0.45,
        ..CHICKEN.wing
    },
};
