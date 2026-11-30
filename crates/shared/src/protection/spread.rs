//! Where on its place a piece lies, beyond its share of it (`Piece::cover`): so
//! a blow on one part of a place (`hit_location`) meets the piece only where it
//! is. A vambrace guards the forearm, not the upper arm; a breast without a back
//! the chest, not the back.

use super::cover::{FRONT_ONLY, FULL_COVER};
use super::cover_limbs::OPEN_BEHIND;
use crate::armour::arms::{ArmsForm, Sides};
use crate::armour::legs::{Cover, LegsForm};
use crate::armour::torso::{Breast, TorsoForm};
use crate::armour::waist::WaistKind;
use crate::body::{Frame, Side};
use crate::creature::{CreatureKind, Location};
use crate::hit_location::{Along, Facing, HitPart};
use crate::item_form::ItemForm;

/// Where on its place a piece lies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spread {
    /// All over it: its cover is the share anywhere on it.
    Even,
    /// Over the front only: all of its cover there, none behind.
    Front,
    /// Along a limb: this stretch of it, on these sides, this much of the way
    /// round (per mille: less when open behind).
    Limb {
        along: Along,
        sides: Sides,
        round: u32,
    },
}

impl Spread {
    /// How much of `part` a piece spread so, covering `cover` of the whole
    /// place, covers, per mille.
    pub fn cover_of(self, cover: u32, part: &HitPart) -> u32 {
        match self {
            Spread::Even => cover,
            Spread::Front => match part.facing {
                Facing::Front => (cover * FULL_COVER / FRONT_ONLY).min(FULL_COVER),
                Facing::Rear => 0,
                Facing::All => cover,
            },
            Spread::Limb {
                along,
                sides,
                round,
            } => {
                let Some(stretch) = part.along() else {
                    return cover;
                };
                let on_side = part.side.is_none_or(|side| on(sides, side));
                if !on_side {
                    return 0;
                }
                stretch.share_under(along) * round / FULL_COVER
            }
        }
    }
}

fn on(sides: Sides, side: Side) -> bool {
    sides.sides().contains(&side)
}

/// Where a piece of this form lies on `location`.
pub(super) fn form_spread(form: &ItemForm, location: Location) -> Spread {
    match (form, location) {
        (ItemForm::Arms(form), Location::Arms) => arms(form),
        (ItemForm::Legs(form), Location::Legs) => legs(form),
        (ItemForm::Waist(form), Location::Legs) if form.kind == WaistKind::Cuirassier => {
            let (top, bottom) = Cover::ThighAndKnee.span(&person());
            Spread::Limb {
                along: Along::of_leg(top, bottom),
                sides: Sides::Both,
                round: FULL_COVER,
            }
        }
        (ItemForm::Torso(form), Location::Torso) if front_only(form) => Spread::Front,
        (ItemForm::Waist(form), Location::Waist) if form.front => Spread::Front,
        _ => Spread::Even,
    }
}

fn arms(form: &ArmsForm) -> Spread {
    let (from, to) = form.reach.span(&person());
    let open = form.rigid() && !form.closed;
    Spread::Limb {
        along: Along::of_arm(from, to),
        sides: form.sides,
        round: if open { OPEN_BEHIND } else { FULL_COVER },
    }
}

fn legs(form: &LegsForm) -> Spread {
    let (top, bottom) = form.cover.span(&person());
    Spread::Limb {
        along: Along::of_leg(top, bottom),
        sides: form.sides,
        round: if form.closed { FULL_COVER } else { OPEN_BEHIND },
    }
}

/// A breast without a back (not Samnite discs, which are a little of both).
fn front_only(form: &TorsoForm) -> bool {
    !form.back && form.breast() != Some(Breast::Discs)
}

fn person() -> Frame {
    Frame::of(CreatureKind::Human).expect("people have a frame")
}
