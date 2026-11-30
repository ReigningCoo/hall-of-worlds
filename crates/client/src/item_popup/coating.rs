//! A coated weapon's or ammunition's poison in its popup (ranged weapons plan
//! PR 8): "Coated with poison: 3 hits left", then each dose as a paste's
//! ("Strength −3"), shown only when known on some herb or fungus
//! (`alchemy::seen_on_item`), else "?".

use shared::alchemy::{Known, Seen, seen_on_item};
use shared::fungus::Fungi;
use shared::herb::Herbs;
use shared::item::Item;
use shared::lang::{Args, Lang};

use super::mixture::held_line;
use crate::common::written;

/// The lines for `item`'s coating, none if it has none.
pub(super) fn coating_lines(item: &Item, known: Known, herbs: &Herbs, lang: &Lang) -> Vec<String> {
    let Some(coating) = item.coating() else {
        return Vec::new();
    };
    let args = Args::new().count("hits", i64::from(coating.hits));
    let mut lines = vec![written(lang.render("item-coated", &args))];
    for seen in seen_on_item(&coating.contents, known, herbs, Fungi::built_in()) {
        lines.push(match seen {
            Seen::Known(dose) => held_line(dose, lang),
            Seen::Unknown => written(lang.render("herb-effect-unknown", &Args::new())),
        });
    }
    lines
}
