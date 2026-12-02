//! A weapon's lines in its popup (weapon damage and armour plan PR 1): its
//! ideal damage in the viewer's hands, "Damage 1.2–3.6" (the blow alone, no
//! Defence or armour, from the least luck to the most: `combat::ideal_damage`),
//! and how its blows are shared, "Cut 60%, Stab 30%, Blunt 10%"; and a
//! hidden part, "Hidden spike" (blunt weapons plan PR 9), which only its own
//! holder ever sees: others are sent it without (`ItemForm::as_seen`).

use shared::blunt::Hidden;
use shared::combat::{DamageType, Weapon, ideal_damage};
use shared::item::Item;
use shared::item_form::ItemForm;
use shared::lang::{Args, Lang};

use crate::common::written;

/// The damage lines for `item` at the viewer's `strength` (with bonuses), or
/// nothing for what is not a weapon.
pub(super) fn weapon_lines(item: &Item, strength: u16, lang: &Lang) -> Vec<String> {
    let Some(weapon) = Weapon::of(item.top()) else {
        return Vec::new();
    };
    let range = ideal_damage(&weapon, strength);
    let args = Args::new()
        .text("low", tenths(range.low))
        .text("high", tenths(range.high));
    let damage = written(lang.render("item-damage", &args));
    let mut lines = vec![damage, split_line(&weapon, lang)];
    lines.extend(hidden_line(item.top(), lang));
    lines
}

/// "Hidden spike", for a blunt weapon with a part kept out of sight.
fn hidden_line(item: &Item, lang: &Lang) -> Option<String> {
    let Some(ItemForm::Blunt(form)) = &item.form else {
        return None;
    };
    let part = match form.hidden {
        Hidden::None => return None,
        Hidden::Spike => "spike",
        Hidden::Blade => "blade",
        Hidden::Chain => "chain",
    };
    let args = Args::new().text("part", part);
    Some(written(lang.render("item-hidden-part", &args)))
}

/// "Cut 60%, Stab 30%, Blunt 10%", leaving out what it never does.
fn split_line(weapon: &Weapon, lang: &Lang) -> String {
    let parts: Vec<String> = DamageType::ALL
        .into_iter()
        .filter_map(|kind| {
            let share = weapon.split.of_type(kind);
            let args = Args::new()
                .text("type", type_key(kind))
                .text("percent", (u32::from(share) / 10).to_string());
            (share > 0).then(|| written(lang.render("item-damage-share", &args)))
        })
        .collect();
    parts.join(", ")
}

fn type_key(kind: DamageType) -> &'static str {
    match kind {
        DamageType::Cut => "cut",
        DamageType::Stab => "stab",
        DamageType::Blunt => "blunt",
    }
}

/// Thousandths of Health as Health to one place: 1234 is "1.2".
fn tenths(thousandths: u64) -> String {
    let tenths = (thousandths + 50) / 100;
    format!("{}.{}", tenths / 10, tenths % 10)
}

#[cfg(test)]
mod tests;
