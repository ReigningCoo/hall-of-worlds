//! Rolling a piece of clothing, each choice from what the ones before allow, so
//! nothing is thrown away.

use super::cloth::{contrasts, dyes, materials, patterns, weaves};
use super::{ClothingForm, ClothingPiece, Garment, GarmentAsk, GarmentOpt, Offer, Pattern, Picker};
use crate::item::Quality;
use crate::rng::Rng;

/// Rolls one of this kind: its garment, material, weave, pattern and colours. A
/// tunic trailing to the floor only comes at Rare and better.
pub fn roll(rng: &mut Rng, piece: ClothingPiece, quality: Quality) -> ClothingForm {
    roll_to(rng, piece, quality, &GarmentAsk::default()).expect("nothing asked is always kept")
}

/// Rolls one as `roll` does, keeping to the garment options `ask` asks
/// (tailoring plan PR 3b: the Shears' and Needle's), or naming the first it
/// couldn't keep to.
pub fn roll_to(
    rng: &mut Rng,
    piece: ClothingPiece,
    quality: Quality,
    ask: &GarmentAsk,
) -> Result<ClothingForm, GarmentOpt> {
    let mut pick = Picker::new(rng, *ask);
    let garment = Garment::roll(&mut pick, piece, offered_at(quality, ask));
    if let Some(opt) = pick.refused() {
        return Err(opt);
    }
    Ok(dressed(rng, garment))
}

/// The options a piece of this kind offers with `ask` kept to as far as it
/// can be, each with the values that could come up, rolled from `rng`.
pub fn offers(
    rng: &mut Rng,
    piece: ClothingPiece,
    quality: Quality,
    ask: &GarmentAsk,
) -> Vec<Offer> {
    let mut pick = Picker::new(rng, *ask);
    Garment::roll(&mut pick, piece, offered_at(quality, ask));
    pick.offers()
}

/// The quality a garment's options are offered at: a design may ask what
/// only finer pieces roll (a trailing tunic, gold thread), so anything
/// asked offers as Legendary. The item's own quality is unchanged.
pub(crate) fn offered_at(quality: Quality, ask: &GarmentAsk) -> Quality {
    match ask.is_empty() {
        true => quality,
        false => Quality::Legendary,
    }
}

/// Its material, weave, pattern and colours rolled for its garment.
fn dressed(rng: &mut Rng, garment: Garment) -> ClothingForm {
    let material = rng.pick_weighted(&materials(&garment));
    let weave = rng.pick_weighted(&weaves(&garment, material));
    let pattern = rng.pick_weighted(&patterns(&garment, material, weave));
    let dye = rng.pick_weighted(&dyes(material));
    let contrast = two_coloured(&garment, pattern).then(|| rng.pick_weighted(&contrasts(dye)));
    ClothingForm {
        garment,
        material,
        weave,
        pattern,
        dye,
        contrast,
    }
}

/// Whether it has a second colour: a pattern, contrasting edges or a lining.
pub(super) fn two_coloured(garment: &Garment, pattern: Pattern) -> bool {
    pattern != Pattern::Plain || garment.contrasting()
}
