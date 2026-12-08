//! A casting pose: both arms (the main one the right), their wrists, the
//! trunk, and a knee lifted to stamp. Angles in radians, as `melee`'s arms:
//! raised from hanging (π/2 straight ahead), swung out to the arm's own side
//! (across the body when negative), the elbow bent; a wrist bent back opens
//! the palm forwards, bent forwards curls the hand.

/// One arm.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Hand {
    pub pitch: f32,
    pub out: f32,
    pub elbow: f32,
    pub wrist: f32,
}

/// Both arms and the body at one point of a cast. `twist` brings the main
/// shoulder forwards, `lean` the trunk forwards, `reach` the body forwards
/// by a share of the legs' length; `stamp` lifts the main side's knee (1 high).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Key {
    pub main: Hand,
    pub other: Hand,
    pub twist: f32,
    pub lean: f32,
    pub reach: f32,
    pub stamp: f32,
}

pub(super) const fn hand(pitch: f32, out: f32, elbow: f32, wrist: f32) -> Hand {
    Hand {
        pitch,
        out,
        elbow,
        wrist,
    }
}

/// Both arms and the trunk (`twist`, `lean`, `reach`), no stamp.
pub(super) const fn key(main: Hand, other: Hand, (twist, lean, reach): (f32, f32, f32)) -> Key {
    Key {
        main,
        other,
        twist,
        lean,
        reach,
        stamp: 0.0,
    }
}

/// Both arms alike.
pub(super) const fn both(arm: Hand, body: (f32, f32, f32)) -> Key {
    key(arm, arm, body)
}

/// `share` of the way from `from` to `to`.
pub(super) fn between(from: &Key, to: &Key, share: f32) -> Key {
    let mix = |a: f32, b: f32| a + (b - a) * share;
    let hands = |a: Hand, b: Hand| Hand {
        pitch: mix(a.pitch, b.pitch),
        out: mix(a.out, b.out),
        elbow: mix(a.elbow, b.elbow),
        wrist: mix(a.wrist, b.wrist),
    };
    Key {
        main: hands(from.main, to.main),
        other: hands(from.other, to.other),
        twist: mix(from.twist, to.twist),
        lean: mix(from.lean, to.lean),
        reach: mix(from.reach, to.reach),
        stamp: mix(from.stamp, to.stamp),
    }
}

/// Eased both ends, 0 to 1.
pub(super) fn smooth(share: f32) -> f32 {
    let share = share.clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}
