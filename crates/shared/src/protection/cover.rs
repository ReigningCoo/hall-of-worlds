//! How much of a place a piece covers, per mille, from its shape: a blow there
//! that misses the cover meets what is under it, or the bare body. First
//! guesses where the form has no measure of its own; the limbs are measured
//! (`cover_limbs`).

use super::cover_limbs::{arms_cover, legs_cover, thighs_and_knees};
use crate::armour::feet::{FeetForm, FeetPiece};
use crate::armour::hands::{Fingers, HandsForm};
use crate::armour::head::{Back, Face, HeadForm, HeadKind};
use crate::armour::neck::{NeckForm, NeckKind};
use crate::armour::shoulders::{ShouldersForm, ShouldersKind};
use crate::armour::torso::{Breast, TorsoForm};
use crate::armour::waist::{Opening, WaistForm, WaistKind, WaistPiece};
use crate::creature::Location;
use crate::item_form::ItemForm;

/// All of a place.
pub const FULL_COVER: u32 = 1000;

/// A piece over the front only (a breast without a back, a front-only waist
/// piece) covers this much of its place.
pub(super) const FRONT_ONLY: u32 = 600;

/// How much of `location` a piece of this form covers: none where it isn't.
pub(super) fn form_cover(form: &ItemForm, location: Location) -> u32 {
    use Location as L;
    match (form, location) {
        (ItemForm::Hands(form), L::Hands) => hands(form),
        (ItemForm::Shoulders(form), L::Shoulders) => shoulders(form),
        (ItemForm::Torso(form), L::Torso) => torso(form),
        (ItemForm::Head(form), L::Head) => head(form),
        (ItemForm::Head(form), L::Neck) => head_neck(form),
        (ItemForm::Arms(form), L::Arms) => arms_cover(form),
        (ItemForm::Legs(form), L::Legs) => legs_cover(form),
        (ItemForm::Legs(form), L::Feet) if form.footed() => FULL_COVER,
        (ItemForm::Waist(form), L::Waist) => waist(form),
        (ItemForm::Waist(form), L::Legs) if form.kind == WaistKind::Cuirassier => {
            thighs_and_knees()
        }
        (ItemForm::Feet(form), L::Feet) => feet(form),
        (ItemForm::Neck(form), L::Neck) => neck(form),
        (ItemForm::Neck(form), L::Shoulders) if form.kind == NeckKind::Mantle => 800,
        _ => 0,
    }
}

/// Open gauntlets leave the fingers.
fn hands(form: &HandsForm) -> u32 {
    match form.fingers {
        Fingers::Open => 750,
        Fingers::Fingered | Fingers::Mitten => FULL_COVER,
    }
}

fn shoulders(form: &ShouldersForm) -> u32 {
    match form.kind() {
        ShouldersKind::Pauldrons => FULL_COVER,
        ShouldersKind::Guards | ShouldersKind::Cape => 900,
        ShouldersKind::Spaulders => 850,
        ShouldersKind::Wing => 600,
        ShouldersKind::Discs => 500,
        ShouldersKind::Ailettes => 300,
    }
}

/// A breast alone leaves the back; three discs leave most of both.
fn torso(form: &TorsoForm) -> u32 {
    if form.breast() == Some(Breast::Discs) {
        300
    } else if form.back {
        FULL_COVER
    } else {
        FRONT_ONLY
    }
}

/// A helmet by how much of the face it leaves, cheek plates and a guard behind;
/// an arming cap the skull, a coif all but the face.
fn head(form: &HeadForm) -> u32 {
    let face: u32 = match form.kind {
        HeadKind::Cap => return 700,
        HeadKind::Coif => return 800,
        HeadKind::Helmet | HeadKind::BevoredHelm => match form.face {
            Face::Open => 650,
            Face::Nasal => 700,
            Face::Spectacles => 750,
            Face::Bars => 850,
            Face::Opening => 880,
            // Sight slits and breaths.
            Face::Faceplate | Face::Slit | Face::Visor(_) | Face::Mask => 980,
        },
    };
    let cheeks = if form.cheeks && !form.face.closed() {
        80
    } else {
        0
    };
    let back = if form.back == Back::None { 50 } else { 0 };
    (face + cheeks).saturating_sub(back).min(FULL_COVER)
}

/// A coif's throat, or a bevored helm's own plates there.
fn head_neck(form: &HeadForm) -> u32 {
    match form.kind {
        HeadKind::Coif => FULL_COVER,
        HeadKind::BevoredHelm => 850,
        HeadKind::Cap | HeadKind::Helmet => 0,
    }
}

/// By the shape hung from the waist: front-only pieces leave the back, side
/// openings a little.
fn waist(form: &WaistForm) -> u32 {
    let shape = match form.piece {
        WaistPiece::Skirt | WaistPiece::Breeches => FULL_COVER,
        WaistPiece::Panels => 800,
        WaistPiece::Fauld | WaistPiece::Tassets => 700,
        WaistPiece::Pteruges => 650,
        WaistPiece::Girdle => 400,
    };
    let front = if form.front { FRONT_ONLY } else { FULL_COVER };
    let opening = match form.opening {
        Opening::Closed => FULL_COVER,
        Opening::Sides | Opening::FrontAndBack => 850,
    };
    shape * front / FULL_COVER * opening / FULL_COVER
}

/// Foot guards leave the sole and heel; bare toes a little.
fn feet(form: &FeetForm) -> u32 {
    match form.piece {
        FeetPiece::FootGuards => 600,
        FeetPiece::Sabatons if form.bare_toes() => 850,
        FeetPiece::Sabatons | FeetPiece::MailShoes => FULL_COVER,
    }
}

/// A bevor guards the front only; a collar is low.
fn neck(form: &NeckForm) -> u32 {
    match form.kind {
        NeckKind::Mantle | NeckKind::Gorget => FULL_COVER,
        NeckKind::Aventail => 900,
        NeckKind::Collar => 700,
        NeckKind::Bevor => 600,
    }
}
