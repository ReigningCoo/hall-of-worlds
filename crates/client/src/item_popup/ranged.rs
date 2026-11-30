//! A ranged weapon's lines in its popup (ranged weapons plan PR 1): its draw
//! weight at its size, "Draw weight 45 kg", a crossbow's spanning, "Spanned
//! with a windlass", and "Two-handed"; ammunition's weapon and damage, and a
//! spanning tool's use (PR 2). What it does when shot comes with the shooting
//! rules (PR 4).

use shared::item::Item;
use shared::item_form::ItemForm;
use shared::lang::{Args, Lang};
use shared::ranged::{Ammo, AmmoForm, Spanning};

use crate::common::written;

/// The lines for `item`, or nothing for what is not a ranged weapon.
pub(super) fn ranged_lines(item: &Item, lang: &Lang) -> Vec<String> {
    if item.kind.is_spanning_tool() {
        return vec![written(lang.render("item-span-tool", &Args::new()))];
    }
    if let Some(ammo) = item.ammo() {
        return ammo_lines(ammo, lang);
    }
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

/// What shoots it, and a warning if it is damaged.
fn ammo_lines(ammo: &AmmoForm, lang: &Lang) -> Vec<String> {
    let weapon = match ammo.make.ammo {
        Ammo::Arrow => "bow",
        Ammo::Bolt => "crossbow",
        Ammo::SlingStone | Ammo::ClayShot | Ammo::LeadBullet => "sling",
        Ammo::BlowgunDart | Ammo::ClayPellet => "blowgun",
        Ammo::SpearThrowerDart => "spearthrower",
    };
    let args = Args::new().text("weapon", weapon);
    let mut lines = vec![written(lang.render("item-ammo-for", &args))];
    if ammo.make.damaged {
        lines.push(written(lang.render("item-ammo-damaged", &Args::new())));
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
