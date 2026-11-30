//! Arms' and legs' cover, measured: how much of the whole limb a piece's span
//! reaches over (on a person's frame, so the same at every size), for each limb
//! it is on, less for pieces only over the front.

use super::cover::FULL_COVER;
use crate::armour::arms::{ArmsForm, Reach};
use crate::armour::legs::{Cover, LegsForm};
use crate::body::Frame;
use crate::creature::CreatureKind;

/// Pieces open behind (strapped, or over the front and outside) cover this much
/// of what they reach over.
pub(super) const OPEN_BEHIND: u32 = 750;

/// The share of the arms: its reach against a whole arm harness's, on one arm
/// or both.
pub(super) fn arms_cover(form: &ArmsForm) -> u32 {
    let frame = person();
    let length = |reach: Reach| {
        let (from, to) = reach.span(&frame);
        (to - from).max(0) as u32
    };
    let share = length(form.reach) * FULL_COVER / length(Reach::Whole).max(1);
    let rigid_open = form.rigid() && !form.closed;
    let open = if rigid_open { OPEN_BEHIND } else { FULL_COVER };
    share.min(FULL_COVER) * open / FULL_COVER * form.sides.count() / 2
}

/// The share of the legs: its cover from the top of the thigh to the ankle, on
/// one leg or both.
pub(super) fn legs_cover(form: &LegsForm) -> u32 {
    let share = leg_share(form.cover);
    let open = if form.closed { FULL_COVER } else { OPEN_BEHIND };
    share * open / FULL_COVER * form.sides.count() / 2
}

/// Cuirassier tassets' share of the legs: the thighs and knees, all round.
pub(super) fn thighs_and_knees() -> u32 {
    leg_share(Cover::ThighAndKnee)
}

fn leg_share(cover: Cover) -> u32 {
    let frame = person();
    // Heights from the ground: the top is above the bottom.
    let length = |cover: Cover| {
        let (top, bottom) = cover.span(&frame);
        (top - bottom).max(0) as u32
    };
    (length(cover) * FULL_COVER / length(Cover::Whole).max(1)).min(FULL_COVER)
}

/// An ordinary person's frame: shares are the same at any size.
fn person() -> Frame {
    Frame::of(CreatureKind::Human).expect("people have a frame")
}
