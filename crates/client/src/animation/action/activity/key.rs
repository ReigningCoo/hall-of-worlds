//! A moment of an activity (`Key`) and an activity's loop of them (`Row`),
//! eased from one key to the next.

use crate::animation::action::melee::Arm;

/// Where the body is at one point of an activity's loop.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Key {
    /// Its place in the loop, 0 to 1.
    pub at: f32,
    /// The arms, as melee moves write them: raised, out to their side, the
    /// elbow bent.
    pub right: Arm,
    pub left: Arm,
    /// The trunk leaning forwards, and its right shoulder brought forwards.
    pub lean: f32,
    pub twist: f32,
    /// How far two-legged bodies crouch: the thighs raised this far from
    /// hanging, the knees bent twice as far (feet staying under the hips).
    pub crouch: f32,
    /// The head bowed (tipped back when negative).
    pub head: f32,
}

/// An activity's loop.
#[derive(Clone, Copy, Debug)]
pub(super) struct Row {
    /// Its keys, by `at` from 0; after the last it eases back to the first.
    pub keys: &'static [Key],
    /// Seconds a loop takes.
    pub period: f32,
    /// The fewest seconds it is shown, however quick (eating, setting down).
    pub least: f32,
    /// The point in the loop that falls as the ability lands (an axe's blow),
    /// if it is timed to it.
    pub strike: Option<f32>,
}

/// Eased from 0 to 1 as `share` goes from 0 to 1.
pub(super) fn smooth(share: f32) -> f32 {
    let share = share.clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

fn between(from: f32, to: f32, share: f32) -> f32 {
    from + (to - from) * share
}

fn arm_between(from: Arm, to: Arm, share: f32) -> Arm {
    Arm {
        pitch: between(from.pitch, to.pitch, share),
        out: between(from.out, to.out, share),
        elbow: between(from.elbow, to.elbow, share),
    }
}

/// Between two keys.
fn key_between(from: &Key, to: &Key, share: f32) -> Key {
    Key {
        at: between(from.at, to.at, share),
        right: arm_between(from.right, to.right, share),
        left: arm_between(from.left, to.left, share),
        lean: between(from.lean, to.lean, share),
        twist: between(from.twist, to.twist, share),
        crouch: between(from.crouch, to.crouch, share),
        head: between(from.head, to.head, share),
    }
}

impl Row {
    /// Where the loop is at `phase` (any number; its fraction counts).
    pub fn at(&self, phase: f32) -> Key {
        let phase = phase.rem_euclid(1.0);
        let keys = self.keys;
        let after = keys.iter().position(|key| key.at > phase);
        let (from, to, span) = match after {
            Some(0) | None => {
                let last = keys[keys.len() - 1];
                let first = keys[0];
                let span = first.at + 1.0 - last.at;
                let since = (phase - last.at).rem_euclid(1.0);
                return key_between(&last, &first, smooth(since / span.max(1e-3)));
            }
            Some(next) => (
                keys[next - 1],
                keys[next],
                keys[next].at - keys[next - 1].at,
            ),
        };
        key_between(&from, &to, smooth((phase - from.at) / span.max(1e-3)))
    }
}
