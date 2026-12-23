//! What the ends of a body's limbs are like as it is dressed: how its hands are held,
//! and whether its fingers and toes are out of sight.

use shared::armour::feet::{FeetForm, FeetPiece};
use shared::armour::hands::Fingers;
use shared::armour::head::Face;
use shared::body::{Feet, Layout};
use shared::clothing::{self, Garment, NeckwearForm};
use shared::underclothes::{Garment as UnderGarment, HoseFeet};

use super::super::Look;
use super::Grips;
use crate::item_art::face_shape::FaceCover;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::item_art) struct Ends {
    pub(in crate::item_art) grips: Grips,
    /// Fingers wholly inside gloves or gauntlets, so not drawn.
    pub(in crate::item_art) gloved: bool,
    /// Toes wholly inside shoes or hose, so not drawn.
    shod: bool,
    /// Ears under a hood, a helmet or long hair, so not drawn.
    pub(in crate::item_art) ears_hidden: bool,
    /// What covers the face, which is pressed flat enough to be behind it.
    pub(in crate::item_art) face: FaceCover,
    /// In shoes with no back.
    backless: bool,
    /// Feet with anything on them at all, a sandal or a foot guard too.
    pub(in crate::item_art) covered: bool,
    /// Legs in anything made for straight ones.
    dressed: bool,
}

impl Ends {
    pub(in crate::item_art) fn of(worn: &[Look]) -> Self {
        let mut ends = Self {
            grips: Grips::of(worn),
            ..Self::default()
        };
        for look in worn {
            ends.dressed |= straightens(look);
            match look {
                Look::Feet { feet, .. } => {
                    ends.shod |= covers_toes(&feet.form);
                    ends.covered = true;
                }
                Look::Head { head, .. } => ends.cover_face(head.form.face),
                Look::Hands { hands, .. } => ends.gloved |= hands.form.fingers != Fingers::Open,
                Look::Set { set, .. } => {
                    ends.gloved |= (set.form.hands.as_ref())
                        .is_some_and(|hands| hands.fingers != Fingers::Open);
                    ends.shod |= set.form.feet.as_ref().is_some_and(covers_toes);
                    ends.covered |= set.form.feet.is_some();
                    if let Some(head) = &set.form.head {
                        ends.cover_face(head.face);
                    }
                }
                Look::Clothing { clothing, .. } => match &clothing.form.garment {
                    Garment::Gloves(gloves) => {
                        ends.gloved |= gloves.fingers != clothing::Fingers::Fingerless;
                    }
                    garment if covers_mouth(garment) && ends.face == FaceCover::None => {
                        ends.face = FaceCover::Cloth;
                    }
                    _ => {}
                },
                Look::Under { under, .. } => {
                    ends.shod |= match &under.form.garment {
                        UnderGarment::Hose(hose) => hose.feet == HoseFeet::Footed,
                        UnderGarment::Socks(_) => true,
                        _ => false,
                    };
                }
                Look::Footwear { footwear, .. } => {
                    ends.covered = true;
                    if footwear.form.open() {
                        continue;
                    }
                    match footwear.form.backless {
                        true => ends.backless = true,
                        false => ends.shod = true,
                    }
                }
                _ => {}
            }
        }
        ends.covered |= ends.shod;
        ends.dressed |= ends.covered;
        ends
    }

    /// Behind a helmet with this face.
    fn cover_face(&mut self, face: Face) {
        if face.closed() {
            self.face = FaceCover::Helmet;
        }
    }

    #[cfg(test)]
    pub(in crate::item_art) fn in_boots() -> Self {
        Self {
            shod: true,
            covered: true,
            dressed: true,
            ..Self::default()
        }
    }

    /// The body whose legs are drawn: one that stands on its toes straightens its bent
    /// ones in hose, trousers and boots, which are cut for straight ones, and stands
    /// flat in shoes.
    pub(in crate::item_art) fn standing(&self, layout: &Layout) -> Layout {
        let mut standing = *layout;
        if self.dressed && layout.parts.feet == Feet::Digitigrade {
            standing.parts.feet = Feet::Plantigrade;
        }
        standing
    }

    /// Whether what is worn hides this body's toes, claws or hooves, so they are not
    /// drawn. A hoof or a bird's foot is seen from behind in backless shoes.
    pub(in crate::item_art) fn hide_feet(&self, layout: &Layout) -> bool {
        self.shod || self.backless && !matches!(layout.parts.feet, Feet::Hooves | Feet::Talons)
    }
}

/// Whether cloth is over the mouth and nose.
fn covers_mouth(garment: &Garment) -> bool {
    match garment {
        Garment::Headcloth(cloth) => cloth.face_covered,
        Garment::Neckwear(neckwear) => neckwear.form == NeckwearForm::Bandana,
        _ => false,
    }
}

/// Whether legs in this are straight.
fn straightens(look: &Look) -> bool {
    match look {
        Look::Legs { .. } => true,
        Look::Set { set, .. } => set.form.legs.is_some(),
        Look::Clothing { clothing, .. } => matches!(
            clothing.form.garment,
            Garment::Trousers(_) | Garment::Skirt(_) | Garment::Robe(_)
        ),
        Look::Under { under, .. } => matches!(
            under.form.garment,
            UnderGarment::Braies(_)
                | UnderGarment::Hose(_)
                | UnderGarment::Socks(_)
                | UnderGarment::Petticoat(_)
        ),
        _ => false,
    }
}

/// Whether foot armour goes over the toes too.
fn covers_toes(feet: &FeetForm) -> bool {
    match feet.piece {
        FeetPiece::Sabatons | FeetPiece::MailShoes => true,
        FeetPiece::FootGuards => feet.toes && !feet.bare_toes(),
    }
}

#[cfg(test)]
mod tests;
