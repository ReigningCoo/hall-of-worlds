//! Rolling a piece of underclothing, each choice from what the ones before allow, so
//! nothing is thrown away.

use super::cloth::{cloths, contrasts, decorations, dyes, materials};
use super::{Decoration, Garment, UnderForm, UnderPiece};
use crate::clothing::{GarmentAsk, GarmentOpt, Offer, Picker, offered_at};
use crate::item::Quality;
use crate::rng::Rng;

/// Rolls one of this kind: its garment, material, cloth, decoration and colours. Gold
/// thread only comes at Rare and better.
pub fn roll(rng: &mut Rng, piece: UnderPiece, quality: Quality) -> UnderForm {
    roll_to(rng, piece, quality, &GarmentAsk::default()).expect("nothing asked is always kept")
}

/// Rolls one as `roll` does, keeping to the garment options `ask` asks
/// (tailoring plan PR 3b: the Shears' and Needle's, the decoration the
/// Needle's), or naming the first it couldn't keep to.
pub fn roll_to(
    rng: &mut Rng,
    piece: UnderPiece,
    quality: Quality,
    ask: &GarmentAsk,
) -> Result<UnderForm, GarmentOpt> {
    let mut pick = Picker::new(rng, *ask);
    let form = picked(&mut pick, piece, offered_at(quality, ask));
    match pick.refused() {
        Some(opt) => Err(opt),
        None => Ok(form),
    }
}

/// The options a piece of this kind offers with `ask` kept to as far as it
/// can be, as `clothing::offers`.
pub fn offers(rng: &mut Rng, piece: UnderPiece, quality: Quality, ask: &GarmentAsk) -> Vec<Offer> {
    let mut pick = Picker::new(rng, *ask);
    picked(&mut pick, piece, offered_at(quality, ask));
    pick.offers()
}

fn picked(pick: &mut Picker, piece: UnderPiece, quality: Quality) -> UnderForm {
    let garment = Garment::roll(pick, piece);
    let rng = &mut *pick.rng;
    let material = rng.pick_weighted(&materials(&garment));
    let cloth = rng.pick_weighted(&cloths(&garment, material));
    let mut choices = decorations(&garment, material);
    if quality < Quality::Rare {
        for (decoration, weight) in &mut choices {
            if *decoration == Decoration::GoldThread {
                *weight = 0;
            }
        }
    }
    // Every list keeps Plain, so this is never empty.
    let decoration = pick.one(GarmentOpt::Decoration, &choices);
    let rng = &mut *pick.rng;
    let dye = rng.pick_weighted(&dyes(&garment, material));
    let contrast = two_coloured(&garment).then(|| rng.pick_weighted(&contrasts(dye)));
    UnderForm {
        garment,
        material,
        cloth,
        decoration,
        dye,
        contrast,
    }
}

/// Whether it has a second colour: striped and parti-coloured hose.
pub(super) fn two_coloured(garment: &Garment) -> bool {
    matches!(garment, Garment::Hose(hose) if hose.two_coloured())
}
