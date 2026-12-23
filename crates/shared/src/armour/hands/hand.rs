//! `Hand`: a hand's measurements, from the body frame.

use crate::body::{Frame, Joint, Layout, Limb, Side};

/// One hand on a body frame, in millimetres, worked out from the frame's hand length
/// as artists proportion it: what hand pieces are built on. It hangs from the wrist
/// with the palm towards the thigh, the back of the hand outwards and the thumb forwards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hand {
    pub side: Side,
    /// The middle of the wrist.
    pub wrist: [i32; 3],
    /// The tip of the longest finger.
    pub tip: [i32; 3],
    /// From the wrist to the tip.
    pub length: i32,
    /// From the wrist to the knuckles.
    pub palm: i32,
    /// Across the knuckles, front to back.
    pub breadth: i32,
    /// From palm to back.
    pub thickness: i32,
    /// The thumb's length, and how far below the wrist it starts.
    pub thumb: i32,
    pub thumb_from: i32,
    /// Fingers other than the thumb.
    pub fingers: u8,
    /// The forearm's radius at the wrist, and how long the forearm is.
    pub wrist_radius: i32,
    pub forearm_length: i32,
}

impl Hand {
    /// This side's hand on this frame, with this many digits, thumb included (half the
    /// fingers its owner has; at least a thumb and one finger).
    pub fn of(frame: &Frame, side: Side, digits: u8) -> Self {
        Self::sized(
            side,
            [Joint::Wrist(side), Joint::Fingertips(side)].map(|joint| frame.joint(joint)),
            digits,
            [frame.hand_length, frame.forearm, frame.wrist_length],
        )
    }

    /// The hand at the end of a body's arm, its last bone; `None` for an arm that isn't
    /// a person's three.
    pub fn of_arm(layout: &Layout, arm: &Limb) -> Option<Self> {
        let [Some(_), Some(fore), Some(hand), None] = arm.bones else {
            return None;
        };
        let joints = layout.joints(arm);
        Some(Self::sized(
            arm.side,
            [joints[2], joints[3]],
            layout.parts.digits,
            [hand.span, fore.radius, fore.span],
        ))
    }

    /// From its wrist to its tip, with its length and the forearm's radius and length.
    fn sized(
        side: Side,
        [wrist, tip]: [[i32; 3]; 2],
        digits: u8,
        [length, forearm, forearm_length]: [i32; 3],
    ) -> Self {
        Self {
            side,
            wrist,
            tip,
            length,
            palm: length * 55 / 100,
            breadth: length * 45 / 100,
            thickness: length * 16 / 100,
            thumb: length * 33 / 100,
            thumb_from: length * 15 / 100,
            fingers: digits.max(2) - 1,
            // As the bare body draws its wrist.
            wrist_radius: forearm * 7 / 10,
            forearm_length,
        }
    }

    /// The digits on each hand of a body with this many fingers in all.
    pub fn digits(fingers: Option<u8>) -> u8 {
        fingers.map_or(5, |fingers| fingers / 2)
    }
}
