//! A bare hand, on from the arm: its palm as more of the arm's ovals, then its fingers
//! and thumb, along the lines gloves are made along (`item_art/hand`) and a little
//! thinner. All in one piece with no bones of its own yet, but each finger is a tube
//! with a ring of points at each joint, so it can have them.

use shared::armour::hands::Hand;
use shared::body::{Layout, Limb};

use super::super::Shaped;
use super::oval::Oval;
use super::tube::tube;
use crate::item_art::hand::{Axes, Digit, Ends, Shape};

/// Points round a finger.
const ROUND: usize = 6;
/// A finger's thickness beside a glove's lines, at its knuckle and at its tip.
const FINGER: [f32; 2] = [1.1, 0.84];
/// A thumb's: the ball of it, in the palm, much thicker.
const THUMB: [f32; 2] = [1.38, 0.92];
/// How thick each is where it begins, out of sight in the palm.
const ROOT: f32 = 0.6;

/// One hand, laid out.
pub(super) struct BareHand {
    axes: Axes,
    shape: Shape,
    gloved: bool,
}

impl BareHand {
    pub(super) fn of(layout: &Layout, arm: &Limb, ends: Ends) -> Option<Self> {
        let hand = Hand::of_arm(layout, arm)?;
        let grip = ends.grips.on(arm.side);
        let axes = Axes::gripping(&hand, grip);
        let shape = Shape::of(&hand, &axes, grip);
        let gloved = ends.gloved;
        Some(Self {
            axes,
            shape,
            gloved,
        })
    }

    /// The palm's ovals, from below the wrist to between the fingers' roots, where it is
    /// closed.
    pub(super) fn palm(&self) -> [Oval; 4] {
        let Shape {
            palm,
            breadth,
            thick,
            ..
        } = self.shape;
        // No further than the knuckles of a glove.
        let end = if self.gloved { 0.98 } else { 1.1 };
        // How far down, half as thick, and how far to the thumb's side and the other.
        [
            (0.16, 0.5, 0.36, 0.36),
            (0.5, 0.48, 0.46, 0.44),
            (0.92, 0.38, 0.465, 0.46),
            (end, 0.2, 0.4, 0.4),
        ]
        .map(|(down, out, front, back)| Oval {
            at: self.axes.at(palm * down, 0.0, 0.0),
            along: self.axes.down,
            outer: thick * out,
            inner: thick * out,
            front: breadth * front,
            back: breadth * back,
        })
    }

    /// The fingers and thumb, begun inside the palm; none in gloves.
    pub(super) fn digits(&self, body: &mut Shaped) {
        if self.gloved {
            return;
        }
        for finger in &self.shape.fingers {
            self.digit(body, finger, [-0.12, 0.1], FINGER);
        }
        let thumb = &self.shape.thumb;
        self.digit(body, thumb, [-0.3, 0.14], THUMB);
    }

    /// One from this share along its line, inside the palm, and out of it by the next, to
    /// its tip, as thick as this there and there.
    fn digit(
        &self,
        body: &mut Shaped,
        digit: &Digit,
        [from, out]: [f32; 2],
        [root, tip]: [f32; 2],
    ) {
        let (long, finger) = (digit.length(), self.shape.finger);
        let mut path = digit.between(out * long, long - finger * 0.6);
        for (_, along) in &mut path {
            *along = finger * (root + (tip - root) * *along / long);
        }
        path.insert(0, (digit.at(from * long).0, finger * ROOT));
        let (end, way) = digit.at(long);
        tube::<ROUND>(body, &path, self.axes.forward, end + way * finger * 0.3);
    }
}
