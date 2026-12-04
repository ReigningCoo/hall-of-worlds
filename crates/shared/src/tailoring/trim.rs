//! What a garment's design asks besides cloth and thread (tailoring plan PR
//! 3b): a fur lining's grams of Fur leather, and gold thread's grams of gold
//! (from a Gold Ingot until Jewellery draws gold thread).

use crate::clothing::{Garment, HeaddressDecoration};
use crate::item::Item;
use crate::item_form::ItemForm;
use crate::material::Material;
use crate::stock::Stock;
use crate::underclothes::Decoration;

/// Gold an underclothing's gold thread takes, in grams (Claude's guess).
pub const GOLD_THREAD_GRAMS: u32 = 5;
/// Gold a headdress's gold net takes, in grams (its weight).
pub const GOLD_NET_GRAMS: u32 = 30;

/// Grams of fur lining `item` has.
pub fn fur_grams(item: &Item) -> u32 {
    match &item.form {
        Some(ItemForm::Clothing(form)) => form.fur_grams(),
        _ => 0,
    }
}

/// Grams of gold thread `item` has.
pub fn gold_grams(item: &Item) -> u32 {
    match &item.form {
        Some(ItemForm::Under(form)) if form.decoration == Decoration::GoldThread => {
            GOLD_THREAD_GRAMS
        }
        Some(ItemForm::Clothing(form)) => match &form.garment {
            Garment::Headdress(headdress)
                if headdress.decoration == HeaddressDecoration::GoldNet =>
            {
                GOLD_NET_GRAMS
            }
            _ => 0,
        },
        _ => 0,
    }
}

/// Whether a piece is Fur leather stock.
pub fn is_fur(item: &Item) -> bool {
    item.stock()
        .is_some_and(|form| form.stock == Stock::Leather && form.material == Material::Fur)
}

/// Whether a piece is a Gold Ingot.
pub fn is_gold(item: &Item) -> bool {
    item.stock()
        .is_some_and(|form| form.stock == Stock::Ingot && form.material == Material::Gold)
}
