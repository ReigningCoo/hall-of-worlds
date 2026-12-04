//! Rolling clothes and underclothes to a request's garment options (tailoring plan PR 3b):
//! the Shears' and the Needle's asks joined, refused as the option of the
//! tool whose ask couldn't be kept to.

use super::ItemForm;
use super::request::{Field, RollRequest};
use crate::clothing::{self, ClothingPiece, GarmentOpt};
use crate::item::Quality;
use crate::rng::Rng;
use crate::underclothes::{self, UnderPiece};

/// The field a garment option is asked in.
pub(super) fn field_of(opt: GarmentOpt) -> Field {
    match opt.sewn() {
        true => Field::Sewn,
        false => Field::Tailored,
    }
}

/// Both tools' asks as one.
fn joined(request: &RollRequest) -> crate::clothing::GarmentAsk {
    (request.tailored.unwrap_or_default()).joined(request.sewn.unwrap_or_default())
}

/// A piece of underclothing keeping to the request's garment options.
pub(super) fn under_to(
    rng: &mut Rng,
    piece: UnderPiece,
    quality: Quality,
    request: &RollRequest,
) -> Result<ItemForm, Field> {
    let form = underclothes::roll_to(rng, piece, quality, &joined(request)).map_err(field_of)?;
    Ok(ItemForm::Under(form))
}

/// A piece of clothing keeping to the request's garment options.
pub(super) fn clothing_to(
    rng: &mut Rng,
    piece: ClothingPiece,
    quality: Quality,
    request: &RollRequest,
) -> Result<ItemForm, Field> {
    let form = clothing::roll_to(rng, piece, quality, &joined(request)).map_err(field_of)?;
    Ok(ItemForm::Clothing(form))
}
