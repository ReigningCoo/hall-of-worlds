//! What one run makes as an item to show, as the server makes it at the
//! least quality: the first piece of glass a melt gives (`melted`), or the
//! blown piece in its glass's colour (`glassblowing::blow`); its name, its
//! chance, and what a form takes.

use bevy::prelude::*;
use shared::craft::{CERTAIN, Draft};
use shared::creature::CreatureKind;
use shared::glassblowing::{GlassChecked, Product, blow, melted};
use shared::id::{Id, stand_ins};
use shared::item::Item;

/// The stand-in id what a run makes is shown under.
const SHOWN: u64 = 0x61A5_1000;

/// What one run makes, to show.
pub(super) fn product_item(checked: &GlassChecked, wearer: CreatureKind) -> Option<Item> {
    let quality = checked.planned().quality;
    let mut ids = stand_ins();
    match checked {
        GlassChecked::Melt { checked, .. } => {
            let mut pieces = melted(checked, quality, None, &mut || Id::stand_in(SHOWN));
            (!pieces.is_empty()).then(|| pieces.swap_remove(0))
        }
        GlassChecked::Blow {
            parts,
            used,
            planned,
        } => parts.with_blowing(|blowing| {
            let history = planned.history.clone();
            blow(
                blowing,
                *used,
                history,
                quality,
                wearer,
                parts.rolls,
                None,
                &mut ids,
            )
            .ok()
            .map(|blown| blown.item)
        }),
    }
}

/// What a melt gives in all, in grams (it may be several pieces).
pub(super) fn melt_grams(checked: &GlassChecked) -> Option<u32> {
    match checked {
        GlassChecked::Melt { checked, .. } => Some(checked.grams),
        GlassChecked::Blow { .. } => None,
    }
}

/// "Common Green Glass", with a melt's weight: "Common Green Glass, 1.6 kg".
pub(super) fn product_name(item: &Item, grams: Option<u32>) -> String {
    let quality = item.quality.map_or(String::new(), |q| format!("{q:?} "));
    let weight = grams.map_or(String::new(), |grams| match grams {
        0..1000 => format!(", {grams} g"),
        _ => format!(", {}.{} kg", grams / 1000, grams % 1000 / 100),
    });
    format!("{quality}{}{weight}", item.name())
}

/// "Chance 87.5%".
pub(super) fn chance_words(chance: u32) -> String {
    // Skill past certain shows as certain, never over 100%.
    let chance = chance.min(CERTAIN);
    let whole = chance / (CERTAIN / 100);
    let tenths = chance % (CERTAIN / 100) / (CERTAIN / 1000);
    match tenths {
        0 => format!("Chance {whole}%"),
        tenths => format!("Chance {whole}.{tenths}%"),
    }
}

/// What a form takes: "Blown with the Blowing Iron and Jacks (no Jacks in a
/// mould), finished on the Pontil; the Lehr anneals it."
pub(super) fn needs_words(draft: &Draft) -> String {
    let Some(product) = Product::of(draft) else {
        return "Glass can't make that.".to_owned();
    };
    let mut words =
        "Blown with the Blowing Iron, shaped with the Jacks (none in a mould)".to_owned();
    if product.pontil {
        words.push_str(", finished on the Pontil");
    }
    words.push_str("; the Lehr anneals it. From one piece of glass.");
    words
}

/// The colour a run fills the steps with at its end: glowing glass.
pub(super) const GLOW: Color = Color::srgb(1.0, 0.55, 0.15);
