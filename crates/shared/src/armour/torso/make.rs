//! What a smith's draft may ask of a torso piece's own parts (smithing plan
//! PR 9): mail's links, weave and rings and whether it has sleeves (decided
//! by the mail pliers), scales' shape and scales' or lamellae's size
//! (decided by the swage block), and the backing scales are fixed to (what
//! Fit is given). Each is given to a rolled piece only where its body has
//! it and its grid allows it, so nothing is made that couldn't be rolled.

use super::{Backing, Links, PlateSize, Rings, ScaleShape, TorsoBody, TorsoForm, Weave};

impl Links {
    pub const ALL: [Self; 4] = [
        Self::Butted,
        Self::Riveted,
        Self::RivetedSolid,
        Self::Welded,
    ];
}

impl Weave {
    pub const ALL: [Self; 3] = [Self::FourInOne, Self::SixInOne, Self::Japanese];
}

impl Rings {
    pub const ALL: [Self; 3] = [Self::Fine, Self::Medium, Self::Coarse];
}

impl ScaleShape {
    pub const ALL: [Self; 5] = [
        Self::Rounded,
        Self::Pointed,
        Self::Square,
        Self::Leaf,
        Self::Coin,
    ];
}

impl PlateSize {
    pub const ALL: [Self; 3] = [Self::Small, Self::Medium, Self::Large];
}

/// One of a torso piece's own parts, as asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TorsoPart {
    Links(Links),
    Weave(Weave),
    Rings(Rings),
    /// Sleeves (mail, ring mail, scale, plated mail, padding) or none.
    Sleeves(bool),
    ScaleShape(ScaleShape),
    /// Scales' or lamellae's size.
    PlateSize(PlateSize),
    Backing(Backing),
}

impl TorsoForm {
    /// Gives it `part`: `false`, and nothing changed, when its body has no
    /// such part or its grid doesn't allow the value.
    pub fn adopt(&mut self, part: TorsoPart) -> bool {
        let mut form = *self;
        if !set_part(&mut form.body, part) || !form.allowed() {
            return false;
        }
        *self = form;
        true
    }
}

/// Sets `part` on `body`, if it has it.
fn set_part(body: &mut TorsoBody, part: TorsoPart) -> bool {
    use TorsoBody as B;
    match (body, part) {
        (B::Mail { links, .. }, TorsoPart::Links(value)) => *links = value,
        (B::Mail { weave, .. }, TorsoPart::Weave(value)) => *weave = value,
        (B::Mail { rings, .. }, TorsoPart::Rings(value)) => *rings = value,
        (
            B::Mail { sleeves, .. }
            | B::RingMail { sleeves }
            | B::Scale { sleeves, .. }
            | B::MailAndPlate { sleeves, .. }
            | B::Padded { sleeves, .. },
            TorsoPart::Sleeves(value),
        ) => *sleeves = value,
        (B::Scale { shape, .. }, TorsoPart::ScaleShape(value)) => *shape = value,
        (B::Scale { size, .. } | B::Lamellar { size, .. }, TorsoPart::PlateSize(value)) => {
            *size = value
        }
        (B::Scale { backing, .. }, TorsoPart::Backing(value)) => *backing = value,
        _ => return false,
    }
    true
}
