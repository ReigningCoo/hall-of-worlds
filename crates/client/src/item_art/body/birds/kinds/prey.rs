//! Hawks, eagles and owls.

use super::{Beak, Build, Eye, Kind, Legs, Tail, Wing};

const YELLOW: [u8; 3] = [224, 176, 48];
const SLATE: [u8; 3] = [70, 74, 84];

/// Broad-shouldered and flat-headed, with a small hooked beak, yellow legs and a long
/// barred tail.
pub(super) const HAWK: Kind = Kind {
    body: Build {
        breast: 1.05,
        chesty: 1.25,
        wide: 1.05,
        neck: 1.1,
        root: 1.0,
        taper: 2.1,
        throat: 0.0,
        back: 1.0,
        sway: 0.0,
        skull: [1.15, 0.98, 1.2],
        boots: 0.25,
    },
    beak: Beak {
        long: 0.3,
        deep: 0.15,
        wide: 0.11,
        hook: 0.95,
        flat: false,
        colour: SLATE,
        tip: [44, 44, 50],
        cere: Some(YELLOW),
    },
    eye: Eye {
        size: 0.1,
        iris: [232, 170, 40],
        ring: None,
        brow: true,
        disc: false,
    },
    ruff: None,
    mask: None,
    legs: Legs {
        colour: YELLOW,
        thick: 1.2,
        claws: 1.5,
    },
    tail: Tail {
        long: 1.15,
        wide: 0.32,
        spread: 0.16,
        wedge: 0.05,
        light: [230, 150, 226],
    },
    wing: Wing {
        arm: 1.0,
        tip: -0.5,
        broad: -0.1,
        round: 0.55,
        fingers: 0.45,
        swept: -0.1,
        bars: false,
        even: false,
    },
};

/// Great shoulders and a flat head with a heavy hooked beak, feathered to its talons,
/// with long broad wings ending in fingers.
pub(super) const EAGLE: Kind = Kind {
    body: Build {
        breast: 1.05,
        chesty: 1.3,
        wide: 1.1,
        neck: 1.05,
        root: 1.0,
        taper: 2.2,
        skull: [1.25, 1.02, 1.2],
        boots: 0.9,
        ..HAWK.body
    },
    beak: Beak {
        long: 0.52,
        deep: 0.25,
        wide: 0.15,
        hook: 0.8,
        ..HAWK.beak
    },
    eye: Eye {
        size: 0.075,
        iris: [226, 172, 66],
        ..HAWK.eye
    },
    ruff: None,
    mask: None,
    legs: Legs {
        thick: 1.35,
        claws: 1.8,
        ..HAWK.legs
    },
    tail: Tail {
        long: 0.95,
        wide: 0.4,
        spread: 0.24,
        wedge: 0.12,
        light: [236, 214, 176],
    },
    wing: Wing {
        arm: 1.25,
        tip: -0.8,
        broad: -0.26,
        round: 0.45,
        fingers: 1.0,
        swept: -0.35,
        bars: false,
        even: false,
    },
};

/// Nearly all head: great eyes to the front in pale discs, a small beak between them,
/// feathered to its toes, with broad round wings.
pub(super) const OWL: Kind = Kind {
    body: Build {
        breast: 1.0,
        chesty: 1.0,
        wide: 0.98,
        neck: 1.35,
        root: 0.95,
        taper: 0.9,
        throat: 0.0,
        back: 1.0,
        sway: 0.0,
        skull: [1.72, 1.02, 1.75],
        boots: 1.0,
    },
    beak: Beak {
        long: 0.25,
        deep: 0.15,
        wide: 0.1,
        hook: 0.9,
        flat: false,
        colour: [84, 76, 66],
        tip: [46, 42, 40],
        cere: None,
    },
    eye: Eye {
        size: 0.135,
        iris: [236, 150, 34],
        ring: None,
        brow: false,
        disc: true,
    },
    ruff: None,
    mask: None,
    legs: Legs {
        colour: [186, 164, 126],
        thick: 1.3,
        claws: 1.5,
    },
    tail: Tail {
        long: 0.85,
        wide: 0.32,
        spread: 0.22,
        wedge: 0.12,
        light: [226, 176, 214],
    },
    wing: Wing {
        arm: 1.0,
        tip: -0.5,
        broad: -0.16,
        round: 1.0,
        fingers: 0.15,
        swept: -0.15,
        bars: false,
        even: false,
    },
};
