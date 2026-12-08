//! Each way of shooting's poses (animation plan PR 4): ready, aimed (drawn or
//! wound back), loosed, and fetching the next shot (or spanning), for the hand
//! holding the weapon (`main`) and the other. Angles in radians, as `melee`'s
//! arms (raised from hanging, swung out to the arm's own side, the elbow bent),
//! and a roll about the upper arm, so an elbow can bend level (a bow drawn).

use super::shot::Shot;

/// An arm in a shot: as `melee::Arm`, and `roll`ed about the upper arm (turned
/// a quarter back, a raised arm's elbow bends towards the body, level).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Arm {
    pub pitch: f32,
    pub out: f32,
    pub elbow: f32,
    pub roll: f32,
}

/// Both arms and the trunk at one point of a shot. `twist` brings the main
/// arm's shoulder forwards, `lean` the trunk forwards, `reach` the body
/// forwards by a share of the legs' length.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Key {
    pub main: Arm,
    pub other: Arm,
    pub twist: f32,
    pub lean: f32,
    pub reach: f32,
}

/// A way of shooting's poses and how it moves between them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Keys {
    pub ready: Key,
    pub aimed: Key,
    pub loosed: Key,
    /// Halfway through reloading: an arrow fetched, a crossbow spanned, a
    /// stone from the pouch; `None` straight back to ready.
    pub fetch: Option<Key>,
    /// How far through the wind-up it is aimed (drawn), held there after.
    pub aim_at: f32,
    /// How the main hand keeps what it holds, turned about the arm's
    /// across from how it hangs at rest (0 as at rest: a bow upright, a
    /// crossbow pointing ahead, a little down (raised by a negative turn); a
    /// quarter turn: a blowgun pointing ahead); `None` lets
    /// it turn with the hand (slings, nets).
    pub level: Option<f32>,
    /// Whirled overhead while aimed (slings, bolas, lassos).
    pub whirl: bool,
    /// Spanned in strokes while fetching (crossbows).
    pub span: bool,
}

const fn arm(pitch: f32, out: f32, elbow: f32) -> Arm {
    rolled(pitch, out, elbow, 0.0)
}

const fn rolled(pitch: f32, out: f32, elbow: f32, roll: f32) -> Arm {
    Arm {
        pitch,
        out,
        elbow,
        roll,
    }
}

/// A drawing arm's roll: its elbow bends level, the hand towards the face.
const DRAWING: f32 = -1.57;

const fn key(main: Arm, other: Arm, (twist, lean, reach): (f32, f32, f32)) -> Key {
    Key {
        main,
        other,
        twist,
        lean,
        reach,
    }
}

const QUARTER: f32 = std::f32::consts::FRAC_PI_2;

/// A way of shooting's poses.
pub(super) fn keys(shot: Shot) -> Keys {
    let plain = |ready, aimed, loosed, fetch, aim_at| Keys {
        ready,
        aimed,
        loosed,
        fetch,
        aim_at,
        level: Some(0.0),
        whirl: false,
        span: false,
    };
    match shot {
        // The bow arm held out ahead (its shoulder forwards), the string drawn
        // to the face, the hand flying back as it is loosed, an arrow fetched
        // from over the shoulder.
        Shot::Bow => plain(
            key(
                arm(1.2, 0.3, 0.2),
                rolled(1.4, 0.6, 1.4, DRAWING),
                (0.3, 0.0, 0.0),
            ),
            key(
                arm(1.55, 0.6, 0.0),
                rolled(1.6, 2.2, 2.6, DRAWING),
                (0.6, 0.0, 0.0),
            ),
            key(
                arm(1.5, 0.65, 0.0),
                rolled(1.6, 2.5, 2.0, DRAWING),
                (0.6, 0.0, 0.0),
            ),
            Some(key(arm(1.0, 0.3, 0.3), arm(2.7, 0.3, 2.2), (0.3, 0.0, 0.0))),
            0.6,
        ),
        // Raised to the cheek, the other hand under it; spanned leaning over.
        Shot::Crossbow => Keys {
            span: true,
            // Held as it hangs, a little down; raised to level.
            level: Some(-0.42),
            ..plain(
                key(arm(0.6, 0.1, 1.1), arm(0.7, -0.3, 1.0), (0.0, 0.0, 0.0)),
                key(arm(1.1, 0.2, 2.0), arm(1.5, -0.5, 0.3), (0.25, 0.0, 0.0)),
                key(arm(1.2, 0.25, 1.9), arm(1.6, -0.5, 0.25), (0.25, -0.1, 0.0)),
                Some(key(
                    arm(0.6, 0.1, 1.2),
                    arm(0.6, -0.1, 1.2),
                    (0.0, 0.45, 0.0),
                )),
                0.4,
            )
        },
        // The tube raised to the mouth, the far hand along it.
        Shot::Blowgun => Keys {
            level: Some(QUARTER),
            ..plain(
                key(arm(0.8, -0.2, 1.3), arm(0.7, -0.1, 1.1), (0.0, 0.0, 0.0)),
                key(arm(1.3, -0.5, 2.0), arm(1.5, -0.2, 0.9), (0.0, 0.05, 0.0)),
                key(arm(1.3, -0.5, 2.0), arm(1.5, -0.2, 0.9), (0.0, 0.12, 0.0)),
                Some(key(
                    arm(0.3, 0.2, 1.4),
                    arm(1.1, -0.2, 1.0),
                    (0.0, 0.0, 0.0),
                )),
                0.4,
            )
        },
        // Wound back behind the head, the other arm pointing, then thrown
        // through, the body following.
        Shot::Overhand => plain(
            key(arm(0.6, 0.2, 1.0), arm(0.6, -0.1, 0.8), (0.0, 0.0, 0.0)),
            key(arm(2.7, 0.6, 1.4), arm(1.4, -0.1, 0.2), (-0.5, -0.1, 0.0)),
            key(arm(1.2, -0.5, 0.1), arm(0.7, 0.2, 0.6), (0.5, 0.25, 0.1)),
            None,
            1.0,
        ),
        // Swung back flat at the side, flung across.
        Shot::Sidearm => plain(
            key(arm(0.6, 0.2, 1.0), arm(0.6, -0.1, 0.8), (0.0, 0.0, 0.0)),
            key(arm(1.5, 1.5, 0.8), arm(1.3, -0.3, 0.3), (-0.6, 0.0, 0.0)),
            key(arm(1.3, -0.9, 0.1), arm(0.8, 0.3, 0.5), (0.5, 0.15, 0.08)),
            None,
            1.0,
        ),
        // Raised over the head and whirled, let go ahead; a stone from the
        // pouch at the hip.
        Shot::Whirl => Keys {
            level: None,
            whirl: true,
            ..plain(
                key(arm(0.5, 0.3, 0.6), arm(0.6, -0.1, 0.8), (0.0, 0.0, 0.0)),
                key(arm(2.7, 0.3, 0.4), arm(1.2, -0.2, 0.4), (-0.2, 0.0, 0.0)),
                key(arm(1.4, -0.3, 0.05), arm(0.8, 0.2, 0.6), (0.4, 0.15, 0.05)),
                Some(key(
                    arm(0.2, 0.2, 1.4),
                    arm(0.6, -0.1, 0.8),
                    (0.0, 0.0, 0.0),
                )),
                0.3,
            )
        },
        // Both hands swung back low at one side, then cast wide ahead.
        Shot::Net => Keys {
            level: None,
            ..plain(
                key(arm(0.6, 0.3, 0.8), arm(0.6, 0.3, 0.8), (0.0, 0.0, 0.0)),
                key(arm(0.9, 1.2, 0.5), arm(0.9, -0.6, 0.6), (-0.6, 0.0, 0.0)),
                key(arm(1.7, 0.3, 0.1), arm(1.7, 0.3, 0.1), (0.3, 0.2, 0.08)),
                None,
                0.8,
            )
        },
    }
}

/// Between two keys.
pub(super) fn between(from: &Key, to: &Key, share: f32) -> Key {
    let mix = |a: f32, b: f32| a + (b - a) * share;
    let arms = |a: Arm, b: Arm| Arm {
        pitch: mix(a.pitch, b.pitch),
        out: mix(a.out, b.out),
        elbow: mix(a.elbow, b.elbow),
        roll: mix(a.roll, b.roll),
    };
    Key {
        main: arms(from.main, to.main),
        other: arms(from.other, to.other),
        twist: mix(from.twist, to.twist),
        lean: mix(from.lean, to.lean),
        reach: mix(from.reach, to.reach),
    }
}
