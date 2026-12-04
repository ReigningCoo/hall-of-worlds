//! A Vat's dye bath (tailoring plan PR 3): the bottles of Dye (`dye::Tint`,
//! tailoring plan PR 2) poured in, blended by the ml, and how much is
//! needed for what goes in.

use crate::dye::Tint;
use crate::item::Item;
use crate::potion::Liquid;

/// Millilitres in a bottle.
pub const BOTTLE_ML: u32 = 100;

/// Grams of goods a millilitre of dye colours (Claude's first guess: a
/// bottle dyes 200 g).
pub const GRAMS_A_ML: u32 = 2;

/// The dye a bottle holds and its ml (a stack counted), if it holds dye.
pub fn dye_in(item: &Item) -> Option<(Tint, u32)> {
    match item.bottle()?.liquid {
        Some(Liquid::Dye(tint)) => Some((tint, BOTTLE_ML * item.count.max(1))),
        _ => None,
    }
}

/// The bath the bottles make, blended by the ml, and its ml; `None` if any
/// isn't dye, or for none.
pub fn bath(bottles: &[&Item]) -> Option<(Tint, u32)> {
    let mut bath: Option<(Tint, u32)> = None;
    for bottle in bottles {
        let (tint, ml) = dye_in(bottle)?;
        bath = Some(match bath {
            None => (tint, ml),
            Some((there, there_ml)) => (there.blend(there_ml, tint, ml), there_ml + ml),
        });
    }
    bath
}

/// The ml of dye `grams` of goods need.
pub fn ml_for(grams: u32) -> u32 {
    grams.div_ceil(GRAMS_A_ML)
}
