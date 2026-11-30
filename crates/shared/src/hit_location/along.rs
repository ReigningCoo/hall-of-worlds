//! Stretches along a limb, per mille, so a part and a piece of armour over the
//! same limb can be compared: an arm from the shoulder (0) to the wrist (1000),
//! a leg from the crotch (0) to the ankle (1000). Measured on a person's frame,
//! so the same at every size, as armour's cover is (`protection`).

use crate::body::Frame;
use crate::creature::CreatureKind;

/// A whole limb, per mille.
pub const WHOLE_LIMB: u32 = 1000;

/// From `from` to `to` along a limb, per mille, `from` ≤ `to`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Along {
    pub from: u32,
    pub to: u32,
}

impl Along {
    /// How much of this stretch `other` reaches over, per mille of it.
    pub fn share_under(self, other: Along) -> u32 {
        let length = self.to.saturating_sub(self.from);
        if length == 0 {
            return 0;
        }
        let over = self
            .to
            .min(other.to)
            .saturating_sub(self.from.max(other.from));
        over * WHOLE_LIMB / length
    }

    /// A stretch of the arm from `from` to `to` millimetres below the shoulder
    /// joint, on a person.
    pub fn of_arm(from: i32, to: i32) -> Along {
        let frame = person();
        let whole = arm_length(&frame);
        let at = |mm: i32| (mm.clamp(0, whole) as u32) * WHOLE_LIMB / whole as u32;
        Along {
            from: at(from.min(to)),
            to: at(from.max(to)),
        }
    }

    /// A stretch of the leg between two heights above the ground, on a person.
    pub fn of_leg(top: i32, bottom: i32) -> Along {
        let frame = person();
        let crotch = frame.hip - frame.thigh;
        let whole = (crotch - frame.ankle).max(1);
        let at =
            |height: i32| ((crotch - height).clamp(0, whole) as u32) * WHOLE_LIMB / whole as u32;
        Along {
            from: at(top.max(bottom)),
            to: at(top.min(bottom)),
        }
    }

    /// Below the shoulder piece (as an arm harness's own top) to the elbow.
    pub(super) fn upper_arm() -> Along {
        let frame = person();
        Along::of_arm(ARM_TOP, frame.elbow_length)
    }

    pub(super) fn forearm() -> Along {
        let frame = person();
        Along::of_arm(frame.elbow_length, arm_length(&frame))
    }

    pub(super) fn thigh() -> Along {
        let frame = person();
        Along::of_leg(frame.hip - frame.thigh, frame.knee + KNEE)
    }

    pub(super) fn knee() -> Along {
        let frame = person();
        Along::of_leg(frame.knee + KNEE, frame.knee - KNEE)
    }

    pub(super) fn shin() -> Along {
        let frame = person();
        Along::of_leg(frame.knee - KNEE, frame.ankle)
    }
}

/// Where an arm's armour starts below the shoulder joint, the shoulder piece
/// taking the rest (as `armour::arms::Reach::Whole` does).
const ARM_TOP: i32 = 100;

/// How far the knee reaches above and below its joint, as a poleyn's span.
const KNEE: i32 = 70;

/// The shoulder joint to the wrist, as `armour::arms::Reach` measures it.
fn arm_length(frame: &Frame) -> i32 {
    (frame.elbow_length + frame.wrist_length - 10).max(1)
}

fn person() -> Frame {
    Frame::of(CreatureKind::Human).expect("people have a frame")
}
