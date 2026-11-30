//! A ranged weapon's lines in its popup (ranged weapons plan PR 1): its draw
//! weight at its size, "Draw weight 45 kg", a crossbow's spanning, "Spanned
//! with a windlass", and "Two-handed". What it does when shot comes with the
//! shooting rules (PR 4).

use shared::item::Item;
use shared::item_form::ItemForm;
use shared::lang::{Args, Lang};
use shared::ranged::Spanning;

use crate::common::written;

/// The lines for `item`, or nothing for what is not a ranged weapon.
pub(super) fn ranged_lines(item: &Item, lang: &Lang) -> Vec<String> {
    let Some(ItemForm::Ranged(form)) = &item.form else {
        return Vec::new();
    };
    let mut lines = Vec::new();
    let draw = form.draw_at(item.made.size);
    if draw > 0 {
        let args = Args::new().text("kg", draw.to_string());
        lines.push(written(lang.render("item-draw", &args)));
    }
    if let Some(spanning) = form.spanning {
        let args = Args::new().text("spanning", spanning_key(spanning));
        lines.push(written(lang.render("item-spanning", &args)));
    }
    if form.hands() == 2 {
        lines.push(written(lang.render("item-two-handed", &Args::new())));
    }
    lines
}

fn spanning_key(spanning: Spanning) -> &'static str {
    match spanning {
        Spanning::Hand => "hand",
        Spanning::BeltHook => "belthook",
        Spanning::GoatsFoot => "goatsfoot",
        Spanning::Pulley => "pulley",
        Spanning::Windlass => "windlass",
        Spanning::Cranequin => "cranequin",
        Spanning::Lever => "lever",
    }
}

#[cfg(test)]
mod tests;
