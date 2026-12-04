//! A finished garment dressed in its cloth (tailoring plan PR 3): the
//! cloth's weave and pattern (clothes), lawn or net (underclothes), and its
//! colours, or the colour a Vat step dyed it. Padding keeps its rolled
//! cover's colour for now.

use super::stage::textile_of;
use crate::armour::Dye;
use crate::clothing::{Pattern, Weave};
use crate::herb::Rgb;
use crate::item::Item;
use crate::item_form::ItemForm;
use crate::stock::StockForm;
use crate::underclothes::Cloth;

/// Puts `cloth`'s weave, pattern and colours on `item` (`dyed` the Vat's
/// colour over them): false when the garment can't be of that cloth.
pub fn dress(item: &mut Item, cloth: &StockForm, dyed: Option<Rgb>) -> bool {
    let textile = textile_of(cloth);
    let dye = (dyed.or(textile.colour)).map_or(Dye::Natural, Dye::Blend);
    let contrast = textile.contrast.map_or(Dye::Natural, Dye::Blend);
    match &mut item.form {
        Some(ItemForm::Clothing(form)) => {
            let weave = cloth.weave.unwrap_or(Weave::Plain);
            let pattern = textile.pattern.unwrap_or(Pattern::Plain);
            if !form.takes_cloth(weave, pattern) {
                return false;
            }
            form.weave = weave;
            form.pattern = pattern;
            form.dye = dye;
            form.contrast = form.two_coloured().then_some(contrast);
            true
        }
        Some(ItemForm::Under(form)) => {
            let woven = textile.cloth.unwrap_or(Cloth::Plain);
            if !form.takes_cloth(woven) {
                return false;
            }
            form.cloth = woven;
            form.dye = dye;
            form.contrast = form.two_coloured().then_some(contrast);
            true
        }
        _ => true,
    }
}
