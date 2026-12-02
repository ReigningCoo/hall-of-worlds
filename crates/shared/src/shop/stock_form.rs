//! Giving a new item in a shop's stock its form (blunt weapons plan PR 6): as
//! `stock_request` asks, except that a blacksmith's blunt weapons are work
//! tools (a hammer, a pickaxe, a crowbar, a shovel, a threshing flail) and
//! nobody else's are, but for a carpenter's hammer, the Mallet (woodwork
//! plan PR 1).

use crate::blunt;
use crate::creature::Size;
use crate::id::Id;
use crate::item::Item;
use crate::item_form::{ItemForm, Limits, Refused, give_commission, give_form_to};
use crate::site::BuildingKind;

use super::stock_request;

/// How many times another shop rolls again for a blunt weapon that isn't a
/// tool before keeping what it has.
const TRIES: u64 = 16;

/// Gives `item`, new in `shop`'s stock, its form from its own seed: a
/// blacksmith's blunt weapon is one of its family's tools, each as likely;
/// any other shop's blunt weapon is rolled again while it comes out a tool.
pub fn give_stock_form(
    shop: BuildingKind,
    item: &mut Item,
    new_id: &mut impl FnMut() -> Id,
) -> Result<(), Refused> {
    let seed = item.id.seed();
    let family = item.kind.blunt_family();
    if shop == BuildingKind::Carpenter && item.kind == crate::item::ItemKind::Hammer {
        let made = give_commission(item, crate::woodwork::MALLET, Size::Medium, &Limits::NONE);
        assert!(made, "the Mallet's own row makes it");
        return Ok(());
    }
    if shop == BuildingKind::Blacksmith
        && let Some(family) = family
    {
        let tools = blunt::tool_names(family);
        if !tools.is_empty() {
            let mut rng = seed.derive("shop tool").rng();
            let name = tools[rng.range_u64(0, tools.len() as u64) as usize];
            let made = give_commission(item, name, Size::Medium, &Limits::NONE);
            assert!(made, "a tool's own row makes it");
            return Ok(());
        }
    }
    let request = stock_request(shop, item.kind, seed);
    if family.is_none() {
        return give_form_to(item, None, seed, &request, new_id);
    }
    let blank = item.clone();
    for attempt in 0..TRIES {
        *item = blank.clone();
        let seed = match attempt {
            0 => seed,
            _ => seed.derive("not a tool").derive(&attempt.to_string()),
        };
        give_form_to(item, None, seed, &request, new_id)?;
        if !matches!(&item.form, Some(ItemForm::Blunt(form)) if form.is_tool()) {
            break;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
