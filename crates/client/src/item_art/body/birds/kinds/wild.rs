//! Crows, ravens and vultures.

use super::{Beak, Build, Eye, Kind, Legs, Tail, Wing};

const BLACK: [u8; 3] = [46, 46, 52];

/// Sleek and black all over, with a stout straight beak and a square tail.
pub(super) const CROW: Kind = Kind {
    body: Build {
        breast: 1.02,
        chesty: 1.1,
        wide: 1.0,
        neck: 1.0,
        root: 1.0,
        taper: 2.3,
        throat: 0.0,
        back: 1.0,
        sway: 0.0,
        skull: [1.0, 0.92, 1.1],
        boots: 0.15,
    },
    beak: Beak {
        long: 0.56,
        deep: 0.15,
        wide: 0.1,
        hook: 0.35,
        flat: false,
        colour: BLACK,
        tip: [62, 62, 68],
        cere: None,
    },
    eye: Eye {
        size: 0.075,
        iris: [70, 46, 34],
        ring: None,
        brow: false,
        disc: false,
    },
    ruff: None,
    mask: None,
    legs: Legs {
        colour: BLACK,
        thick: 1.1,
        claws: 0.9,
    },
    tail: Tail {
        long: 1.0,
        wide: 0.36,
        spread: 0.2,
        wedge: 0.05,
        light: [240, 226, 206],
    },
    wing: Wing {
        arm: 1.05,
        tip: -0.66,
        broad: -0.06,
        round: 0.35,
        fingers: 0.7,
        swept: 0.0,
        bars: false,
        even: false,
    },
};

/// Heavier than a crow, its throat shaggy, its beak great and arched and its tail a
/// wedge.
pub(super) const RAVEN: Kind = Kind {
    body: Build {
        neck: 1.05,
        throat: 0.45,
        taper: 2.2,
        skull: [1.0, 0.86, 1.15],
        ..CROW.body
    },
    beak: Beak {
        long: 0.68,
        deep: 0.2,
        wide: 0.12,
        hook: 0.6,
        ..CROW.beak
    },
    eye: Eye {
        size: 0.065,
        ..CROW.eye
    },
    tail: Tail {
        long: 1.12,
        wide: 0.32,
        spread: 0.22,
        wedge: 0.42,
        ..CROW.tail
    },
    wing: Wing {
        arm: 1.12,
        tip: -0.74,
        round: 0.2,
        fingers: 0.8,
        ..CROW.wing
    },
    ..CROW
};

/// Hunched, a small bare head on a thin neck out of a ruff, with vast broad wings and a
/// short tail.
pub(super) const VULTURE: Kind = Kind {
    body: Build {
        breast: 0.95,
        chesty: 1.05,
        wide: 1.05,
        neck: 0.92,
        root: 1.0,
        taper: 3.4,
        throat: 0.0,
        back: 1.0,
        sway: -0.12,
        skull: [0.72, 0.72, 1.15],
        boots: 0.35,
    },
    beak: Beak {
        long: 0.52,
        deep: 0.17,
        wide: 0.1,
        hook: 0.85,
        flat: false,
        colour: [104, 98, 92],
        tip: [206, 192, 164],
        cere: Some([92, 90, 96]),
    },
    eye: Eye {
        size: 0.055,
        iris: [120, 84, 46],
        ring: None,
        brow: true,
        disc: false,
    },
    ruff: Some([232, 222, 204]),
    mask: None,
    legs: Legs {
        colour: [138, 130, 126],
        thick: 1.2,
        claws: 1.0,
    },
    tail: Tail {
        long: 0.72,
        wide: 0.42,
        spread: 0.3,
        wedge: 0.18,
        light: [170, 150, 130],
    },
    wing: Wing {
        arm: 1.2,
        tip: -0.86,
        broad: -0.28,
        round: 0.5,
        fingers: 1.0,
        swept: -0.35,
        bars: false,
        even: false,
    },
};
