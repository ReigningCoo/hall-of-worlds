//! Wild birds' and bats' bodies (Bestiary plan PR 18), from the research's sizes
//! (`docs/context/research-creatures.md`): crows, ravens, hawks, eagles, owls
//! and vultures with hooked beaks, and bats on leather wings. Feathers' and
//! coats' colours are the looks' (`sheet::wild_coats::wild_bird_looks`); a vulture's bare
//! head is a marking.

use super::super::parts::{Ears, Feet, NONE, Parts, Snout, Tail, Wings};
use super::drawn_heads::{CAT_HEAD, DUCK_HEAD};
use super::sexes::{Sex, Sexes};
use super::{Beast, Bird, CHICKEN_HEAD, Plan};

/// A wild bird's: a hooked beak, gripping toes, folded wings and a short
/// spread tail.
const WILD_BIRD: Parts = Parts {
    snout: Snout::Hooked,
    feet: Feet::Talons,
    wings: Wings::Folded,
    tail_shape: Tail::Fan,
    ..NONE
};

/// Hens bigger than cocks, as birds of prey's are.
const HENS_BIGGER: Sexes = Sexes {
    male: Sex {
        size: 920,
        ..Sex::of(NONE)
    },
    female: Sex {
        size: 1080,
        ..Sex::of(NONE)
    },
};

/// A crow: a sleek black bird, leaning forwards on short legs.
pub(super) const CROW: Beast = Beast {
    name: "Crow",
    plan: Plan::Bird(Bird {
        hips: 100,
        body: (230, 60),
        barrel: (62, 72),
        leg: 10,
        neck: (60, 20, 24),
        head: (70, 5, &CHICKEN_HEAD),
    }),
    parts: Parts {
        snout_length: 40,
        tail: 110,
        ..WILD_BIRD
    },
    sexes: None,
};

/// A raven: a crow half as big again, with a heavy beak and a shaggy throat.
pub(super) const RAVEN: Beast = Beast {
    name: "Raven",
    plan: Plan::Bird(Bird {
        hips: 130,
        body: (300, 60),
        barrel: (82, 92),
        leg: 13,
        neck: (80, 20, 30),
        head: (90, 5, &CHICKEN_HEAD),
    }),
    parts: Parts {
        snout_length: 60,
        beard: 20,
        tail: 150,
        ..WILD_BIRD
    },
    sexes: None,
};

/// A hawk: compact, upright on long yellow legs, a short hooked beak.
pub(super) const HAWK: Beast = Beast {
    name: "Hawk",
    plan: Plan::Bird(Bird {
        hips: 120,
        body: (240, 45),
        barrel: (72, 82),
        leg: 12,
        neck: (45, 10, 26),
        head: (68, 0, &CHICKEN_HEAD),
    }),
    parts: Parts {
        snout_length: 26,
        tail: 150,
        ..WILD_BIRD
    },
    sexes: Some(HENS_BIGGER),
};

/// An eagle: big and broad-chested, upright, a great hooked beak.
pub(super) const EAGLE: Beast = Beast {
    name: "Eagle",
    plan: Plan::Bird(Bird {
        hips: 210,
        body: (420, 45),
        barrel: (130, 150),
        leg: 22,
        neck: (95, 15, 45),
        head: (120, 0, &CHICKEN_HEAD),
    }),
    parts: Parts {
        snout_length: 60,
        tail: 250,
        ..WILD_BIRD
    },
    sexes: Some(HENS_BIGGER),
};

/// An owl: round, nearly upright, a big flat-faced head on almost no neck,
/// with ear tufts and a small hooked beak.
pub(super) const OWL: Beast = Beast {
    name: "Owl",
    plan: Plan::Bird(Bird {
        hips: 110,
        body: (250, 20),
        barrel: (105, 110),
        leg: 14,
        neck: (25, 0, 50),
        head: (115, 0, &CHICKEN_HEAD),
    }),
    parts: Parts {
        snout_length: 20,
        ears: 30,
        ear_shape: Ears::Long,
        tail: 90,
        ..WILD_BIRD
    },
    sexes: Some(HENS_BIGGER),
};

/// A vulture: big and hunched, a long bare neck out of a ruff, a long hooked
/// beak.
pub(super) const VULTURE: Beast = Beast {
    name: "Vulture",
    plan: Plan::Bird(Bird {
        hips: 230,
        body: (450, 55),
        barrel: (150, 160),
        leg: 24,
        neck: (210, 35, 28),
        head: (110, 15, &CHICKEN_HEAD),
    }),
    parts: Parts {
        snout_length: 70,
        tail: 200,
        ..WILD_BIRD
    },
    sexes: None,
};

/// Swans: cobs bigger, with a much bigger knob on the bill.
const SWANS: Sexes = Sexes {
    male: Sex {
        knob: 34,
        size: 1060,
        ..Sex::of(NONE)
    },
    female: Sex {
        knob: 17,
        size: 940,
        ..Sex::of(NONE)
    },
};

/// A mute swan: twice a goose's height with its long neck up, its body deep
/// over short legs, a black knob over its bill and a pointed tail.
pub(super) const MUTE_SWAN: Beast = Beast {
    name: "Mute swan",
    plan: Plan::Bird(Bird {
        hips: 330,
        body: (520, 68),
        barrel: (180, 205),
        leg: 30,
        neck: (500, 4, 38),
        head: (150, 20, &DUCK_HEAD),
    }),
    parts: Parts {
        snout: Snout::Bill,
        snout_length: 95,
        knob: 24,
        feet: Feet::Webbed,
        wings: Wings::Folded,
        tail: 120,
        tail_shape: Tail::Fan,
        ..NONE
    },
    sexes: Some(SWANS),
};

/// A bat: a small furred body on short legs, a fox-like face with tall ears,
/// and leather wings folded along its sides.
pub(super) const BAT: Beast = Beast {
    name: "Bat",
    plan: Plan::Bird(Bird {
        hips: 70,
        body: (200, 40),
        barrel: (60, 62),
        leg: 8,
        neck: (25, 10, 30),
        head: (75, 5, &CAT_HEAD),
    }),
    parts: Parts {
        snout: Snout::Muzzle,
        snout_length: 22,
        ears: 45,
        ear_shape: Ears::Long,
        feet: Feet::Talons,
        wings: Wings::Leather,
        ..NONE
    },
    sexes: None,
};
